"""Select whole parent cards with Shift-drag and wrap them in an offline While."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "initial", "op": {"constant": 2}},
        {"id": "one", "op": {"constant": 1}},
        {"id": "limit", "op": {"constant": 4}},
        {"id": "next", "label": "次の値 / Next", "op": "add", "inputs": ["initial", "one"]},
        {"id": "done", "label": "完了 / Done", "op": "greater", "inputs": ["next", "limit"]},
        {"id": "out", "op": "display", "inputs": ["next"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {
        "initial": {"x": 0, "y": 0},
        "one": {"x": 0, "y": 165},
        "limit": {"x": 0, "y": 330},
        "next": {"x": 300, "y": 85},
        "done": {"x": 300, "y": 245},
        "out": {"x": 600, "y": 85},
    }}},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    overlay = page.locator("#selectionMarquee")

    def card(node):
        return page.locator(f'#nodes .node[data-id="{node}"]')

    def assert_selection(*ids):
        expected = sorted(ids)
        assert page.evaluate("[...selected].sort()") == expected
        assert page.locator("#nodes .node.selected").evaluate_all(
            "items => items.map(n => n.dataset.id).sort()"
        ) == expected
        assert page.evaluate("project") == fixture
        assert page.evaluate("[undo.length, redo.length, dirty]") == [0, 0, False]

    def marquee(first, last, *, reverse=False, add=False, cancel=None, ime=False, partial=False):
        a, b = card(first).bounding_box(), card(last).bounding_box()
        start = (a["x"] - 15, a["y"] - 15)
        end = (b["x"] + b["width"] + 15,
               b["y"] + (b["height"] / 2 if partial else b["height"] + 15))
        if reverse:
            start, end = end, start
        # Only blank canvas starts a marquee, never a card, pin or route.
        assert page.evaluate("""([x,y]) => {
            const hit = document.elementFromPoint(x,y)
            return hit.closest('#canvas') !== null && !hit.closest('.node,path')
        }""", start)
        transform = page.evaluate("[dx, dy, scale]")
        if ime:
            page.dispatch_event("#search", "compositionstart")
        if add:
            page.keyboard.down("Control")
        page.keyboard.down("Shift")
        page.mouse.move(*start)
        page.mouse.down()
        page.mouse.move(*end, steps=8)
        if ime:
            assert not overlay.count()
        else:
            assert overlay.is_visible()
            if cancel:
                page.keyboard.press(cancel)
                assert not overlay.count()
        page.mouse.up()
        page.keyboard.up("Shift")
        if add:
            page.keyboard.up("Control")
        if ime:
            page.dispatch_event("#search", "compositionend")
        assert not overlay.count()
        assert page.evaluate("[dx, dy, scale]") == transform

    def cancel_wire():
        # An armed wire must not survive Shift+blank and attach to the next
        # clicked input. The existing state input must still come from initial.
        card("limit").locator(".pin.out").click()
        assert page.evaluate("wire") == "limit"
        box = card("next").bounding_box()
        x, y = box["x"] - 15, box["y"] - 15
        page.keyboard.down("Shift")
        page.mouse.click(x, y)
        page.keyboard.up("Shift")
        assert page.evaluate("wire") is None
        assert not overlay.count()
        card("next").locator('.pin[data-index="0"]').click()
        assert page.evaluate("node('next').inputs") == ["initial", "one"]
        assert page.evaluate("project") == fixture
        assert page.evaluate("[undo.length, redo.length, dirty]") == [0, 0, False]

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.evaluate("doc => load(doc, '範囲選択')", fixture)
        run(3)
        marquee("next", "done")
        assert_selection("next", "done")
        marquee("next", "done", partial=True)
        assert_selection("next")
        marquee("done", "done", add=True, reverse=True)
        assert_selection("next", "done")

        # Re-read client rectangles after zooming. An aborted replacement
        # keeps the original selection and the entire saved layout.
        old_scale = page.evaluate("scale")
        page.click("#out")
        page.click("#out")
        assert page.evaluate("scale") < old_scale
        for key in ("Escape", "Delete"):
            marquee("one", "one", cancel=key)
            assert_selection("next", "done")
        marquee("one", "one", ime=True)
        assert_selection("next", "done")
        marquee("one", "one")
        assert_selection("one")
        cancel_wire()
        marquee("next", "done", reverse=True)
        assert_selection("next", "done")

        card("next").click(button="right")
        page.click('#menu [data-action="wrap-while"]')
        page.select_option("#loopWrapState", value="initial")
        page.select_option("#loopWrapStop", value="done")
        page.fill("#loopWrapLimit", "3")
        page.click("#loopWrapApply")
        page.wait_for_selector("#loopWrapDialog", state="hidden")
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        assert page.evaluate("project.subgraphs[0].stop") == "done"
        run(5)
        page.click("#undo")
        assert page.evaluate("project") == fixture
        run(3)

    assert not errors, errors
    browser.close()
    print("OK: ja/en marquee, zoom, Ctrl+Shift, Esc, Delete, wire cancel, synthetic IME, wrap, run and undo")
