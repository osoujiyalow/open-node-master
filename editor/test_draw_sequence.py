"""Draw one sequence step around a constant and an adder on the parent canvas."""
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

fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 2}},
        {"id": "one", "op": {"constant": 1}},
        {"id": "next", "label": "次の値 / Next", "op": "add", "inputs": ["seed", "one"]},
        {"id": "out", "op": "display", "inputs": ["next"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {
        "seed": {"x": 0, "y": 0}, "one": {"x": 0, "y": 180},
        "next": {"x": 300, "y": 180}, "out": {"x": 600, "y": 180},
    }}},
}


def check_sequence(doc):
    parent = {n["id"]: n for n in doc["graph"]["nodes"]}
    assert set(parent) == {"seed", "next", "out"}
    assert parent["seed"]["op"] == {"constant": 2}
    assert parent["out"]["inputs"] == ["next"] and parent["next"]["inputs"] == ["seed"]
    seq = parent["next"]["op"]["sequence"]
    body, = doc["subgraphs"]
    assert seq["steps"] == [{"id": body["id"], "version": body["version"]}]
    assert not seq.get("cleanup")
    nodes = {n["id"]: n for n in body["graph"]["nodes"]}
    assert len(nodes) == 3
    result = nodes[body["output"]]
    assert result["op"] == "add"
    arg, literal = [nodes[key]["op"] for key in result["inputs"]]
    assert arg["param"] == {"index": 0, "ty": "number"} and literal == {"constant": 1}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    canvas = page.locator("#canvas")
    dialog = page.locator("#sequenceWrapDialog")

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, [...selected].sort()])")

    def draw(mode):
        # Selecting just the adder leaves both inputs outside the rectangle.
        a = card("next" if mode == "two_inputs" else "one").bounding_box()
        b = card("next").bounding_box()
        start = (a["x"] - 15, min(a["y"], b["y"]) - 15)
        end = (b["x"] + b["width"] + 15, max(n["y"] + n["height"] for n in (a, b)) + 15)
        if lang == "en":
            start, end = end, start
        assert page.evaluate("""([x,y]) => {
            const hit = document.elementFromPoint(x,y);
            return !!hit?.closest('#canvas') && !hit.closest('.node,path');
        }""", start)
        page.mouse.click(*start, button="right")
        page.click('#diagramPalette [data-draw-loop="sequence"]')
        expect(canvas).to_have_attribute("data-draw-loop", "sequence")
        page.mouse.move(*start)
        page.mouse.down()
        page.mouse.move(*end, steps=8)
        expect(page.locator("#selectionMarquee")).to_be_visible()
        assert sorted(page.locator(".marqueeHit").evaluate_all("arr => arr.map(b => b.dataset.id)")) == (
            ["next"] if mode == "two_inputs" else ["next", "one"])
        if mode == "escape":
            page.keyboard.press("Escape")
        page.mouse.up()
        expect(page.locator("#canvas[data-draw-loop], #selectionMarquee, .marqueeHit")).to_have_count(0)
        if mode == "two_inputs":
            expect(page.locator("#report")).to_have_class("error")
        if mode in ("cancel", "apply"):
            expect(dialog).to_be_visible()
            expect(dialog.locator(".wrappedControls")).to_have_text("one")
            page.dispatch_event("#search", "compositionstart")
            page.click("#sequenceWrapApply")
            page.dispatch_event("#search", "compositionend")
            expect(dialog).to_be_visible()
            page.click("#sequenceWrapCancel" if mode == "cancel" else "#sequenceWrapApply")
        expect(dialog).to_be_hidden()

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 3}, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '順次領域 / Sequence')", fixture)
        page.click("#out")
        run()
        card("one").locator(".nodeTitle").click()
        before = snapshot()
        for mode in ("escape", "cancel", "two_inputs"):
            draw(mode)
            assert snapshot() == before

        draw("apply")
        assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 1, 0, True]
        wrapped = page.evaluate("project")
        check_sequence(wrapped)
        expect(card("next").locator(".sequenceExpand")).to_have_attribute("aria-expanded", "true")
        expect(card("next").locator(".sequenceStep")).to_have_count(1)
        expect(card("next").locator(".sequenceHeading")).to_have_text("手順 1" if lang == "ja" else "Step 1")
        expect(card("next").locator('.sequencePreview[data-step="0"]')).to_be_visible()
        run()
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        check_sequence(json.loads(data))
        page.click("#undo")
        assert page.evaluate("project") == fixture
        assert page.evaluate("[undo.length, redo.length]") == [0, 1]
        run()
        page.click("#redo")
        assert page.evaluate("project") == wrapped
        name = "順次-" + lang
        page.once("dialog", lambda d: d.accept() if d.type == "confirm" else d.dismiss())
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json", "buffer": data})
        page.wait_for_function("n => name === n && !job", arg=name)
        check_sequence(page.evaluate("project"))
        run()

    # One extra step is legal at depth 31, including a repeated external input.
    # The same operation at depth 32 would break even an otherwise valid graph.
    for depth in (31, 32):
        layers = []
        for i in range(depth):
            target = {"id": "d" + str(i + 1), "version": 1}
            result = ({"id": "sum", "op": "add", "inputs": ["p", "p"]} if i + 1 == depth else
                      {"id": "sum", "op": {"call": target}, "inputs": ["p"]})
            layers.append({"id": "d" + str(i), "version": 1, "output": "sum", "graph": {"nodes": [
                {"id": "p", "op": {"param": {"index": 0, "ty": "number"}}}, result]}})
        nested = {"schema_version": 2, "layout": {}, "subgraphs": layers, "graph": {"nodes": [
            {"id": "seed", "op": {"constant": 2}},
            {"id": "root", "op": {"call": {"id": "d0", "version": 1}}, "inputs": ["seed"]},
            {"id": "out", "op": "display", "inputs": ["root"]}]}}
        page.evaluate("doc => load(doc, 'Depth')", nested)
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 4}, page.inner_text("#report")
        page.evaluate("i => { scope = i; selected = new Set(['sum']); render(); }", depth)
        before = snapshot()
        page.evaluate("openSequenceWrap(new Set(['sum']))")
        if depth == 32:
            expect(dialog).to_be_hidden()
            expect(page.locator("#report")).to_contain_text("32")
            assert snapshot() == before
        else:
            page.click("#sequenceWrapApply")
            assert page.evaluate("defs().length") == 32
            page.evaluate("() => { scope = 0; render(); }")
            page.click("#run")
            page.wait_for_function("!job")
            assert page.evaluate("result?.outputs") == {"out": 4}, page.inner_text("#report")

    assert not errors, errors
    browser.close()
    print("OK: ja/en sequence drawing, cancel, multiple input rejection, overview, undo, save and execution")
