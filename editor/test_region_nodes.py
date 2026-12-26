"""Add, edit and remove an isolated node inside an expanded region, offline."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
    from .region_fixture import fixture, operands
else:
    from bundle_path import DEFAULT_HTML
    from region_fixture import fixture, operands

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="region"]')
    add = card.locator(".loopAddNode")
    remove = page.locator("#innerRemoveDialog")

    def child(key):
        return card.locator(f'.branchDiagram > .branchBodyNode[data-body-id="{key}"]')

    def load(doc):
        page.evaluate("doc => load(doc, '領域内ノード / Region nodes')", doc)
        if kind == "sequence":
            card.locator(".sequenceExpand").click()
            step = "0" if version == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{step}"]').click()
        else:
            card.locator(".branchExpand").click()
            card.locator(".branchChoice").select_option(index=version - 1)
        expect(child("sum")).to_be_visible()
        assert f"処理 @{version}" in child("sum").get_attribute("title")

    def nodes(doc):
        return doc["subgraphs"][version - 1]["graph"]["nodes"]

    def snapshot():
        return page.evaluate("str([project, scope, wire, frameTrail(), undo, redo, dirty])")

    def request_remove(key):
        if lang == "ja":
            child(key).click(button="right")
        else:
            child(key).press("Shift+F10")

    def apply(name, label):
        dialog = page.locator(f"#inner{name}Dialog")
        button = dialog.locator(f"#inner{name}Apply")
        expect(button).to_have_text(label)
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        button.click()
        expect(dialog).to_be_visible()
        assert snapshot() == before
        page.dispatch_event("#search", "compositionend")
        button.click()
        dialog.wait_for(state="detached")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, version in (("branch", 1), ("text_branch", 2), ("sequence", 1), ("sequence", 2)):
            original = fixture(kind)
            load(original)
            before = snapshot()
            page.dispatch_event("#search", "compositionstart")
            add.click()
            expect(page.locator("#innerAddDialog")).to_be_hidden()
            page.dispatch_event("#search", "compositionend")
            assert snapshot() == before

            add.click()
            page.select_option("#innerAddKind", value="constant")
            apply("Add", "追加" if lang == "ja" else "Add")
            added = page.evaluate("project")
            key, = {n["id"] for n in nodes(added)} - {n["id"] for n in nodes(original)}
            expected = deepcopy(original)
            nodes(expected).append({"id": key, "op": {"constant": 0}, "inputs": []})
            assert added["subgraphs"] == expected["subgraphs"]
            assert added["graph"] == original["graph"]
            expect(child(key)).to_be_visible()
            card.locator(f'.loopConstantEdit[data-body-id="{key}"]').click()
            expect(page.locator("#loopConstantValue")).to_have_value("0")
            page.fill("#loopConstantValue", "9")
            page.click("#loopConstantApply")
            edited = deepcopy(added)
            nodes(edited)[-1]["op"]["constant"] = 9
            assert page.evaluate("project") == edited
            request_remove(key)
            expect(remove.locator("#innerRemoveName")).to_contain_text(key)
            apply("Remove", "削除" if lang == "ja" else "Remove")
            expect(child(key)).to_have_count(0)
            expect(child("sum")).to_be_visible()
            removed = page.evaluate("project")
            assert removed["subgraphs"] == original["subgraphs"]
            assert removed["graph"] == original["graph"]
            assert all(key not in group for group in removed["layout"].get("onm3", {}).values())
            assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 3, 0, True]
            for state in (edited, added, original):
                page.click("#undo")
                assert page.evaluate("project") == state
            for state in (added, edited, removed):
                page.click("#redo")
                assert page.evaluate("project") == state

            # An isolated constant may be the region output or feed a connected node.
            protected = deepcopy(original)
            protected["subgraphs"][version - 1]["output"] = "補正"
            load(protected)
            before = snapshot()
            for name in ("補正", operands(protected, version)[1]):
                request_remove(name)
                expect(remove).to_be_hidden()
                assert snapshot() == before

            # Replacing the child with the same ID invalidates an open confirmation.
            load(original)
            request_remove("補正")
            expect(remove).to_be_visible()
            page.evaluate("""v => {
                const list = defs()[v - 1].graph.nodes;
                const i = list.findIndex(n => n.id === '補正');
                list[i] = {...list[i], op:{constant:42}};
            }""", version)
            before = snapshot()
            page.click("#innerRemoveApply")
            expect(remove).to_be_visible()
            assert snapshot() == before
            page.click("#innerRemoveCancel")
            remove.wait_for(state="detached")

            shared = deepcopy(original)
            shared["graph"]["nodes"].append({**deepcopy(shared["graph"]["nodes"][1]), "id": "other"})
            load(shared)
            before = snapshot()
            expect(add).to_have_count(0)
            request_remove("補正")
            expect(remove).to_be_hidden()
            assert snapshot() == before

        # Saving sorts keys. Reopen the wired Japanese choice by key, not by row.
        kind, version = "text_branch", 2
        original = fixture(kind)
        load(original)
        add.click()
        page.click("#innerAddApply")
        card.locator('.loopConstantEdit[data-body-id="constant1"]').click()
        page.fill("#loopConstantValue", "9")
        page.click("#loopConstantApply")
        request_remove("sum")
        page.click('#innerWireDialog [data-index="1"]')
        card.locator('.innerOutput[data-body-id="constant1"]').click()
        card.locator('.innerInput[data-body-id="sum"][data-index="1"]').click()
        request_remove("旧値")
        page.click("#innerRemoveApply")
        with page.expect_download() as download:
            page.click("#save")
        saved = json.loads(download.value.path().read_bytes())
        assert operands(saved, 2) == ["base", "constant1"]
        assert operands(saved, 1) == ["base", "旧値"]
        page.evaluate("doc => load(doc, '再読込 / Reopen')", saved)
        card.locator(".branchExpand").click()
        expect(card.locator(".branchChoice option:checked")).to_contain_text("停止")
        expect(child("sum")).to_have_attribute("data-body-id", "sum")
        assert "処理 @2" in child("sum").get_attribute("title")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 19}, page.inner_text("#report")

    assert not errors, errors
    browser.close()
    print("OK: ja/en branch, step and cleanup nodes, IME, undo, output, stale target and shared guards")
