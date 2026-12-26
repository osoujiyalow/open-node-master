"""Check focus and hover feedback for keyboard and click wiring inside expanded loops."""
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
    hint = page.locator(".innerConnectionHint")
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

    stop = loop.locator('.innerTerminal[data-role="stop"]')

    def cleared():
        assert not hint.is_visible()
        assert not page.locator(".innerDragPreview, .innerDragHint").is_visible()

    def check(control, status, keyboard=True):
        if keyboard:
            control.focus()
        else:
            control.hover()
        assert hint.is_visible()
        assert hint.get_attribute("data-status") == status
        message = hint.text_content().strip()
        if status == "valid":
            assert ("選択して接続" if lang == "ja" else "Select to connect") in message, message
        elif lang == "ja":
            assert re.search(r"[ぁ-んァ-ヶ一-龯]", message), message
        else:
            assert re.search(r"[a-zA-Z]{2,}", message) and not re.search(r"[ぁ-んァ-ヶ一-龯]", message), message
        if keyboard:
            hint_id = hint.get_attribute("id")
            assert hint_id and hint_id in (control.get_attribute("aria-describedby") or "").split()
            assert control.evaluate("el => el === document.activeElement")
        assert snapshot() == before
        return hint.get_attribute("id")

    for lang, kind, index, expected in [("ja", "for", 1, 9), ("en", "while", 0, -1)]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        load(fixture(kind))
        original = page.evaluate("project")
        before = snapshot()
        port = target(index)
        source().click()
        check(port, "valid", keyboard=False)
        page.mouse.move(4, 4)
        cleared()
        described = check(port, "valid")
        port.dispatch_event("pointerleave")
        loop.locator(".loopDiagram").dispatch_event("scroll")
        assert hint.is_visible() and port.get_attribute("aria-describedby") == described
        port.blur()
        cleared()
        assert described not in (port.get_attribute("aria-describedby") or "").split()
        check(output, "valid")
        page.keyboard.press("Escape")
        cleared()
        assert not inputs.count() and not output.is_visible() and snapshot() == before

        source().press("Enter")
        check(port, "valid")
        source().press("Enter")
        cleared()
        assert not inputs.count() and snapshot() == before

        source().press("Enter")
        check(port, "valid")
        page.evaluate("render()")
        cleared()
        assert not inputs.count() and snapshot() == before
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()
        source().press("Enter")
        check(port, "valid")
        page.keyboard.press("Enter")
        cleared()
        verify(page.evaluate("project"), original, index)
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        run(expected)
        page.click("#undo")
        assert page.evaluate("project") == original
        cleared()

        doc = fixture("while")
        body = doc["subgraphs"][0]
        nodes(body)["next"]["inputs"] = ["amount", "state"]
        body["graph"]["nodes"].append({"id": "finish", "op": {"constant": True}})
        load(doc)
        before = snapshot()
        page.mouse.move(4, 4)
        for name, status in (("amount", "invalid"), ("done", "unchanged"), ("finish", "valid")):
            source(name).press("Enter")
            check(stop, status, keyboard=False)
            page.mouse.move(4, 4)
            cleared()
            check(stop, status)
            if status != "valid":
                page.keyboard.press("Escape")
                cleared()
                assert snapshot() == before

        page.keyboard.press("Enter")
        cleared()
        assert page.evaluate("project.subgraphs[0].stop") == "finish"
        assert page.evaluate("undo.length") == 1
        run(-1)
        page.click("#undo")
        assert page.evaluate("project.subgraphs[0].stop") == "done"
        cleared()

    assert not errors, errors
    browser.close()
    print("OK: ja/en focus and hover hints, aria-describedby, Escape, redraw, Enter and undo")
