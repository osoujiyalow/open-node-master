"""Rewire a private branch, step or cleanup on the parent diagram, offline."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def ref(version):
    return {"id": "処理", "version": version}


def fixture(kind):
    selector, spec = {
        "branch": (True, {"when_true": ref(1), "when_false": ref(2)}),
        "text_branch": ("停止", {"arms": {"測定開始": ref(1), "停止": ref(2)}, "default": ref(3)}),
        "sequence": (10, {"steps": [ref(1)], "cleanup": ref(2)}),
    }[kind]
    base = {"param": {"index": 0, "ty": "number"}} if kind == "sequence" else {"constant": 10}
    # Every definition has the same local IDs. Only the displayed version may change.
    bodies = [{**ref(v), "output": "sum", "graph": {"nodes": [
        {"id": "base", "op": base},
        {"id": "旧値", "op": {"constant": v}},
        {"id": "補正", "op": {"constant": 7}},
        {"id": "flag", "op": {"constant": True}},
        {"id": "sum", "op": "add", "inputs": ["base", "旧値"]},
    ]}} for v in range(1, 4 if kind == "text_branch" else 3)]
    return {"schema_version": 2, "layout": {}, "subgraphs": bodies, "graph": {"nodes": [
        {"id": "selector", "op": {"constant": selector}},
        {"id": "region", "op": {kind: spec}, "inputs": ["selector"]},
        {"id": "out", "op": "display", "inputs": ["region"]},
    ]}}


def operands(doc, version):
    body, = [d for d in doc["subgraphs"] if d["version"] == version]
    return next(n["inputs"] for n in body["graph"]["nodes"] if n["id"] == "sum")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="region"]')
    pane = card.locator(".branchDiagram")
    child = pane.locator(':scope > .branchBodyNode[data-body-id="sum"]')
    dialog = page.locator("#innerWireDialog")
    second = dialog.locator('button[data-index="1"]')
    target = pane.locator('.innerInput[data-body-id="sum"][data-index="1"]')

    def source(key):
        return pane.locator(f'.innerOutput[data-body-id="{key}"]')

    def snapshot():
        return page.evaluate("str([project, scope, wire, frameTrail(), undo, redo, dirty])")

    def show(v):
        if kind == "sequence":
            if child.is_visible():
                card.locator(".sequenceOverview").click()
            key = "0" if v == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{key}"]').click()
        else:
            card.locator(".branchChoice").select_option(index=v - 1)
        expect(child).to_be_visible()
        expect(child).to_have_attribute("data-body-id", "sum")
        assert f"処理 @{v}" in child.get_attribute("title")

    def load(doc):
        page.evaluate("doc => load(doc, '領域内配線 / Region wiring')", doc)
        card.locator(".sequenceExpand" if kind == "sequence" else ".branchExpand").click()
        show(version)

    def run(value):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": value}, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, version in (("branch", 1), ("text_branch", 2), ("sequence", 1), ("sequence", 2)):
            original = fixture(kind)
            load(original)
            page.evaluate("selected = new Set(['region'])")
            before = snapshot()
            page.dispatch_event("#search", "compositionstart")
            child.click(button="right")
            expect(dialog).to_be_hidden()
            page.dispatch_event("#search", "compositionend")
            if lang == "ja":
                child.click(button="right")
            else:
                child.press("Shift+F10")
            expect(dialog).to_be_visible()
            expect(dialog.locator('button[data-index="0"]')).to_contain_text("base")
            expect(second).to_contain_text("入力 2" if lang == "ja" else "Input 2")
            expect(second).to_contain_text("旧値")
            page.dispatch_event("#search", "compositionstart")
            second.click()
            expect(dialog).to_be_visible()
            assert snapshot() == before
            page.dispatch_event("#search", "compositionend")
            second.click()
            dialog.wait_for(state="detached")
            disconnected = deepcopy(original)
            operands(disconnected, version).pop()
            assert page.evaluate("project") == disconnected
            assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
            expect(pane.locator('path[data-source="base"][data-target="sum"]')).to_have_count(1)
            expect(pane.locator('path[data-source="旧値"][data-target="sum"]')).to_have_count(0)

            before = snapshot()
            source("flag").click()
            expect(card.locator(".innerTerminal")).to_have_count(0)
            if target.is_visible() and target.is_enabled():
                target.click()
            assert snapshot() == before
            if source("flag").get_attribute("aria-pressed") == "true":
                source("flag").click()

            source("補正").click()
            expect(target).to_be_visible()
            target.hover()
            hint = page.locator(".innerConnectionHint")
            expect(hint).to_be_visible()
            rect = hint.bounding_box()
            assert rect["x"] + rect["width"] < child.bounding_box()["x"]
            expect(card.locator('.innerTerminal, .innerInput[data-index="0"]')).to_have_count(0)
            # A retained input button must not reconnect an old version after switching previews.
            target.evaluate("b => window.oldRegionInput = b")
            show(3 - version)
            page.evaluate("window.oldRegionInput.click()")
            assert snapshot() == before
            show(version)
            source("補正").click()
            page.dispatch_event("#search", "compositionstart")
            target.click()
            page.dispatch_event("#search", "compositionend")
            assert snapshot() == before
            if not target.is_visible():
                source("補正").click()
            if lang == "ja":
                target.click()
            else:
                target.press("Escape")
                expect(target).to_have_count(0)
                assert snapshot() == before
                source("補正").hover()
                page.mouse.down()
                box = source("補正").bounding_box()
                page.mouse.move(box["x"] + box["width"] + 10, box["y"])
                expect(target).to_be_visible()
                box = target.bounding_box()
                page.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2, steps=4)
                expect(page.locator(".innerDragPreview")).to_be_visible()
                page.mouse.up()
            page.keyboard.press("Delete")
            expect(child).to_be_focused()
            assert page.evaluate("[...selected]") == ["region"]
            updated = deepcopy(disconnected)
            operands(updated, version).append("補正")
            assert page.evaluate("project") == updated
            assert page.evaluate("[scope, wire, undo.length, redo.length]") == [0, None, 2, 0]
            expect(pane.locator('path[data-source="補正"][data-target="sum"][data-index="1"]')).to_have_count(1)
            # Cleanup receives the seed but does not replace the step's result.
            run(11 if kind == "sequence" and version == 2 else 17)
            with page.expect_download() as download:
                page.click("#save")
            saved = json.loads(download.value.path().read_bytes())
            assert operands(saved, version) == ["base", "補正"]
            page.click("#undo")
            assert page.evaluate("project") == disconnected
            page.click("#undo")
            assert page.evaluate("project") == original
            run(12 if kind == "text_branch" else 11)
            page.click("#redo")
            page.click("#redo")
            assert page.evaluate("project") == updated

            shared = deepcopy(original)
            owner = shared["graph"]["nodes"][1]
            shared["graph"]["nodes"].append({**deepcopy(owner), "id": "other"})
            load(shared)
            before = snapshot()
            expect(card.locator(".innerOutput, .innerInput")).to_have_count(0)
            child.click(button="right")
            child.press("Shift+F10")
            expect(dialog).to_be_hidden()
            assert snapshot() == before

        kind, version = "branch", 1
        typed = fixture(kind)
        for d in typed["subgraphs"]:
            for n in d["graph"]["nodes"][:2]:
                n["op"]["constant"] = {"dtype": "i16", "value": "2"}
        load(typed)
        before = snapshot()
        child.click(button="right")
        expect(dialog.locator("#innerWireNotice")).to_contain_text(
            "再接続できない" if lang == "ja" else "cannot be reconnected")
        page.click("#innerWireCancel")
        dialog.wait_for(state="detached")
        assert snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en branch, step and cleanup rewiring, type guards, stale input, IME, save, undo and sharing")
