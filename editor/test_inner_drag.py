"""Drag within expanded loops, including cancellation and click compatibility."""
from copy import deepcopy
import re
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(kind="for"):
    ref = {"id": "step", "version": 1}
    op = {"for_loop": {"body": ref}} if kind == "for" else {
        "while_loop": {"body": ref, "max_iterations": 3}}
    parent = [
        {"id": "count", "op": {"constant": 3}},
        # A parent and a child may share an ID. Only the local operand is wanted.
        {"id": "amount", "op": {"constant": 3}},
        {"id": "loop", "op": op, "inputs": ["count", "amount"] if kind == "for" else ["amount"]},
        {"id": "out", "op": "display", "inputs": ["loop"]},
    ]
    inner = [
        {"id": "state", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
        {"id": "amount", "op": {"constant": 2}},
        {"id": "next", "op": "add", "inputs": ["state"]},
    ]
    body = {**ref, "output": "next", "graph": {"nodes": inner}}
    if kind == "while":
        inner[-1].update(op="subtract", inputs=["", "state"])
        inner.append({"id": "done", "op": {"constant": True}})
        body["stop"] = "done"
    return {"schema_version": 2, "layout": {}, "graph": {"nodes": parent}, "subgraphs": [body]}


def nodes(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


def verify(doc, original, index):
    assert nodes(doc)["loop"]["inputs"] == nodes(original)["loop"]["inputs"]
    inner = nodes(doc["subgraphs"][0])
    assert inner.keys() == nodes(original["subgraphs"][0]).keys()
    assert inner["amount"]["op"] == {"constant": 2}
    assert inner["next"]["inputs"] == (["state", "amount"] if index else ["amount", "state"])


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes [data-id="loop"]')
    inputs = loop.locator(".innerInput")
    preview = page.locator(".innerDragPreview")
    hint = page.locator(".innerDragHint")
    output = loop.locator('.innerTerminal[data-role="output"]')

    def source(name="amount"):
        return loop.locator(f'.innerOutput[data-body-id="{name}"]')

    def target(index):
        return loop.locator(f'.innerInput[data-body-id="next"][data-index="{index}"]')

    def load(doc):
        page.evaluate("doc => load(doc, '枠内配線')", doc)
        loop.locator(".loopExpand").click()
        assert not inputs.count()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    def center(control):
        box = control.bounding_box()
        assert box
        return box["x"] + box["width"] / 2, box["y"] + box["height"] / 2

    def start_drag(name="amount"):
        source(name).scroll_into_view_if_needed()
        x, y = center(source(name))
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x + 12, y + 9, steps=4)

    def check_hint(status, before):
        assert preview.get_attribute("data-status") == status
        assert snapshot() == before
        if status == "free":
            assert not hint.is_visible()
            return
        assert hint.is_visible()
        explanation = hint.text_content().strip()
        assert explanation
        japanese = re.search(r"[ぁ-んァ-ヶ一-龯]", explanation)
        if lang == "ja":
            assert japanese, explanation
        else:
            assert not japanese and re.search(r"[a-zA-Z]{2,}", explanation), explanation

    def drop(control, before, status="valid"):
        page.mouse.move(*center(control), steps=8)
        check_hint(status, before)
        page.mouse.up()

    def cleared():
        assert not preview.is_visible() and not hint.is_visible()
        assert not inputs.count() and not output.is_visible()
        assert source().get_attribute("aria-pressed") != "true"

    def expand():
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()

    for lang, kind, index, expected in [("ja", "for", 1, 9), ("en", "while", 0, -1)]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        load(fixture(kind))
        original = page.evaluate("project")
        before = snapshot()

        page.dispatch_event("#search", "compositionstart")
        start_drag()
        assert not preview.is_visible()
        page.mouse.up()
        page.dispatch_event("#search", "compositionend")
        cleared()
        assert snapshot() == before

        start_drag()
        target(index).focus()
        page.keyboard.press("Enter")
        assert preview.is_visible() and snapshot() == before
        assert not page.locator(".innerConnectionHint").count()
        page.keyboard.press("Escape")
        page.mouse.up()
        cleared()
        start_drag("next")
        drop(target(index), before, "invalid")
        cleared()
        assert snapshot() == before

        for cancel in ("escape", "outside", "ime", "blur", "scroll", "pointercancel"):
            start_drag()
            assert preview.is_visible() and target(index).is_visible()
            assert not target(1 - index).count()
            x, y = center(target(index))
            if cancel == "escape":
                page.keyboard.press("Escape")
                page.mouse.move(x, y, steps=5)
            elif cancel == "outside":
                page.mouse.move(x, y, steps=5)
                check_hint("valid", before)
                page.mouse.move(4, 4, steps=5)
                check_hint("free", before)
            elif cancel in ("blur", "scroll", "pointercancel"):
                page.mouse.move(x, y, steps=5)
                assert target(index).evaluate('el => el.classList.contains("innerDropTarget")')
                if cancel == "pointercancel":
                    page.evaluate('window.dispatchEvent(new PointerEvent("pointercancel", {pointerId:1}))')
                elif cancel == "scroll":
                    loop.locator(".loopDiagram").dispatch_event("scroll")
                else:
                    page.evaluate('window.dispatchEvent(new Event("blur"))')
                assert not preview.is_visible()
            else:
                page.mouse.move(x, y, steps=5)
                page.dispatch_event("#search", "compositionstart")
            page.mouse.up()
            if cancel == "ime":
                page.dispatch_event("#search", "compositionend")
            cleared()
            assert snapshot() == before, cancel

        start_drag()
        assert preview.is_visible()
        drop(target(index), before)
        cleared()
        assert page.evaluate("[scope, wire, undo.length, redo.length]") == [0, None, 1, 0]
        after = page.evaluate("project")
        verify(after, original, index)
        assert after["graph"] == original["graph"]
        run(expected)
        page.click("#undo")
        assert page.evaluate("project") == original
        expand()

        # A subsequent ordinary click must survive drag-related click suppression.
        source().click()
        assert not preview.is_visible() and target(index).is_visible()
        target(index).click()
        cleared()
        assert page.evaluate("project") == after
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        run(expected)

        before = snapshot()
        start_drag()
        assert preview.is_visible() and output.is_visible()
        drop(output, before)
        cleared()
        changed = deepcopy(after)
        changed["subgraphs"][0]["output"] = "amount"
        assert page.evaluate("project") == changed
        assert page.evaluate("[scope, undo.length]") == [0, 2]
        run(2)
        page.click("#undo")
        assert page.evaluate("project") == after
        run(expected)
        page.click("#redo")
        assert page.evaluate("project") == changed
        run(2)

        doc = fixture("while")
        body = doc["subgraphs"][0]
        nodes(body)["next"]["inputs"] = ["amount", "state"]
        body["graph"]["nodes"].append({"id": "finish", "op": {"constant": True}})
        load(doc)
        stop = loop.locator('.innerTerminal[data-role="stop"]')
        before = snapshot()
        for name, status in [("amount", "invalid"), ("done", "unchanged")]:
            start_drag(name)
            drop(stop, before, status)
            cleared()
            assert snapshot() == before
        start_drag("finish")
        drop(stop, before)
        cleared()
        assert page.evaluate("project.subgraphs[0].stop") == "finish"
        run(-1)
        page.click("#undo")
        assert page.evaluate("project.subgraphs[0].stop") == "done"

    assert not errors, errors
    browser.close()
    print("OK: ja/en inner drag status hints, input, next, stop, cancellation, clicks and undo")
