"""Draw a loop around existing operations using the canvas palette and real pointer coordinates."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)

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
    canvas = page.locator("#canvas")
    dialog = page.locator("#loopWrapDialog")

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, [...selected].sort()])")

    def cancelled(before):
        expect(dialog).to_be_hidden()
        expect(page.locator("#canvas[data-draw-loop], #selectionMarquee, .marqueeHit")).to_have_count(0)
        expect(page.locator("#nodes .node.selected")).to_have_attribute("data-id", "one")
        assert snapshot() == before

    def draw(kind, cancel=None):
        # Only half the comparison lies inside the For rectangle. While includes
        # the whole comparison, drawing from bottom-right to top-left.
        a, b = card("next").bounding_box(), card("done").bounding_box()
        start = (a["x"] - 15, a["y"] - 15)
        end = (b["x"] + b["width"] + 15,
               b["y"] + (b["height"] / 2 if kind == "for_loop" else b["height"] + 15))
        if kind == "while_loop":
            start, end = end, start
        assert page.evaluate("""([x,y]) => {
            const hit = document.elementFromPoint(x,y);
            return !!hit?.closest('#canvas') && !hit.closest('.node,path');
        }""", start)
        page.mouse.click(*start, button="right")
        page.click(f'#diagramPalette [data-draw-loop="{kind}"]')
        expect(page.locator("#menu")).to_be_hidden()
        expect(canvas).to_have_attribute("data-draw-loop", kind)
        if cancel == "before":
            page.keyboard.press("Escape")
            return
        page.mouse.move(*start)
        page.mouse.down()
        page.mouse.move(*end, steps=8)
        if cancel == "during":
            expect(page.locator("#selectionMarquee")).to_be_visible()
            page.keyboard.press("Escape")
        page.mouse.up()
        if cancel == "during":
            return
        expect(dialog).to_be_visible()
        expect(page.locator("#loopWrapOutput")).to_contain_text("next")
        page.select_option("#loopWrapState", value="initial")
        if kind == "for_loop":
            page.check("#loopWrapDirect")
            page.fill("#loopWrapIterations", "３" if language == "ja" else "3")
            page.check("#loopWrapHistory")
        else:
            expect(page.locator("#loopWrapStop")).to_have_value("done")
            page.fill("#loopWrapLimit", "4")
        page.click("#loopWrapCancel" if cancel else "#loopWrapApply")
        expect(dialog).to_be_hidden()
        expect(page.locator("#canvas[data-draw-loop], #selectionMarquee")).to_have_count(0)

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", language)
        page.evaluate("doc => load(doc, '枠を描く / Draw a loop')", fixture)
        page.click("#out")
        run({"out": 3})
        card("one").locator(".nodeTitle").click()
        before = snapshot()
        for when in ("before", "during", "dialog"):
            draw("for_loop", cancel=when)
            cancelled(before)

        draw("for_loop")
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        assert page.evaluate("op(node('next')) === 'for_loop' && op(node('done')) === 'greater'")
        history = page.evaluate("""() => {
            const h = nodes().find(n => n.op === 'history' && n.inputs[0] === 'next');
            return nodes().find(n => n.op === 'display' && n.inputs[0] === h.id).id;
        }""")
        run({"out": 5, history: [3, 4, 5]})
        page.click("#undo")
        assert page.evaluate("project") == fixture
        assert page.evaluate("[undo.length, redo.length]") == [0, 1]

        # A cancelled replacement must preserve an existing redo entry, too.
        card("one").locator(".nodeTitle").click()
        before = snapshot()
        draw("while_loop", cancel="dialog")
        cancelled(before)
        draw("while_loop")
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        assert page.evaluate("op(node('next')) === 'while_loop' && defs()[0].stop === 'done'")
        run({"out": 5})  # 3, 4, 5 > 4, before the fourth iteration.
        page.click("#undo")
        assert page.evaluate("project") == fixture
        run({"out": 3})

    assert not errors, errors
    browser.close()
    print("OK: ja/en palette loop drawing, partial and reverse drag, cancellation, history and undo")
