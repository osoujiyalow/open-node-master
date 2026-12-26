"""Drag a loop body node in the parent view without changing the dataflow."""
import json
from pathlib import Path
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML


def document(kind):
    doc = json.loads((root / "examples/early_exit.onm").read_text(encoding="utf-8"))
    doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                             if n["id"] in ("count", "seed", "loop", "final")]
    if kind == "while":
        loop = doc["graph"]["nodes"][2]
        loop["op"] = {"while_loop": {"body": {"id": "step", "version": 1}, "max_iterations": 5}}
        loop["inputs"] = ["seed"]
    # These coordinates belong to the separate body editor, not the parent.
    doc["layout"] = {"onm3": {"main": {"seed": {"x": 35, "y": 148}}}}
    return doc


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes [data-id="loop"]')
    toggle = owner.locator(".loopExpand")
    stage = owner.locator(".loopDiagramStage")
    item = stage.locator('.loopBodyNode[data-body-id="next"]')

    def expand():
        if toggle.get_attribute("aria-expanded") != "true":
            toggle.click()
        expect(item).to_be_visible()

    def geometry():
        return stage.evaluate("""s => {
            const node = s.querySelector('.loopBodyNode[data-body-id="next"]');
            const pin = s.querySelector('.innerOutput[data-body-id="next"]');
            const a = s.getBoundingClientRect(), b = node.getBoundingClientRect();
            const scale = a.width / s.offsetWidth;
            const incoming = s.querySelector('path[data-source="state"][data-target="next"]');
            const outgoing = s.querySelector('path[data-source="next"][data-target="done"]');
            const end = incoming.getPointAtLength(incoming.getTotalLength());
            const start = outgoing.getPointAtLength(0);
            return [(b.left-a.left)/scale, (b.top-a.top)/scale,
                    end.x,end.y,start.x,start.y,
                    parseFloat(pin.style.left), parseFloat(pin.style.top)];
        }""")

    def drag(dy, cancel=False):
        # The middle column holds only "next". Vertical moves keep over 20 px
        # clearance from adjacent columns, away from stage edges and pins.
        box = item.bounding_box()
        x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x, y + dy * page.evaluate("scale"), steps=9)
        if cancel:
            page.keyboard.press("Escape")
        page.mouse.up()

    def shifted(before, dy):
        current = geometry()
        for index, (old, new) in enumerate(zip(before, current)):
            assert abs(new - old - (dy if index % 2 else 0)) < 2, (before, current, dy)

    for lang, kind in [("ja", "for"), ("en", "while")]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        original = document(kind)
        page.evaluate("doc => load(doc, '展開 / Expanded')", original)
        expand()
        if kind == "while":
            old_scale = page.evaluate("scale")
            page.click("#out")
            assert page.evaluate("scale") < old_scale
        before = geometry()
        drag(42, cancel=True)
        assert page.evaluate("scope === 0 && !dirty && !undo.length && !redo.length")
        assert page.evaluate("project") == original
        shifted(before, 0)
        drag(-48)
        assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 1, 0, True]
        shifted(before, -48)
        moved = page.evaluate("project")
        assert moved["layout"] != original["layout"]
        assert moved["layout"]["onm3"]["main"] == original["layout"]["onm3"]["main"]
        assert {**moved, "layout": original["layout"]} == original

        page.click("#undo")
        assert page.evaluate("project") == original
        expand()
        shifted(before, 0)
        page.click("#redo")
        assert page.evaluate("project") == moved
        expand()
        shifted(before, -48)

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert json.loads(data)["layout"] == moved["layout"]
        page.set_input_files("#file", {"name": "配置.onm", "mimeType": "application/json", "buffer": data})
        page.wait_for_function("name === '配置' && !job")
        expand()
        shifted(before, -48)
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"final": 5}, page.inner_text("#report")

        item.click()
        page.wait_for_selector("#frameApply")
        assert page.evaluate("current().id") == "step"
        assert page.evaluate("[...selected]") == ["next"]
        assert page.evaluate("!dirty && !undo.length && !redo.length")
        page.click("#frameBack")

    page.evaluate("doc => load(doc, 'Reverse')", document("for"))
    expand()
    page.evaluate("""() => {
        const loop = node("loop"), body = frameTarget(loop, 0);
        const move = (id,x) => moveInnerBlock(loop,body,body.graph.nodes.find(n=>n.id===id),x,10);
        move("next",257);
        move("done",134);
    }""")
    path = stage.locator('path[data-source="next"][data-target="done"]')
    assert " H" in path.get_attribute("d")
    assert page.evaluate("undo.length") == 2

    large = document("for")
    large["subgraphs"][0]["graph"]["nodes"].extend(
        {"id": f"extra{i}", "op": {"constant": i}} for i in range(30))
    page.evaluate("doc => load(doc, 'Large')", large)
    expand()
    item.evaluate("b => b.scrollIntoView({block:'center'})")
    scroll = stage.evaluate("s => s.parentNode.scrollTop")
    assert scroll > 0
    before = geometry()
    drag(18)
    shifted(before, 18)
    assert stage.evaluate("s => s.parentNode.scrollTop") == scroll

    assert not errors, errors
    browser.close()
    print("OK: For/While inner move, zoom, wire and pin geometry, Escape, undo/redo, persistence and click")
