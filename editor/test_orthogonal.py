"""Check visible automatic data wires and the underlying document in offline Chromium."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def load(x, y, repeated=False):
        page.evaluate("""({x,y,repeated}) => load({
          schema_version:2, subgraphs:[],
          graph:{nodes:[
            {id:"入力", op:{constant:42}},
            {id:"sink", op:repeated ? "add" : "display", inputs:repeated ? ["入力","入力"] : ["入力"]}
          ]},
          layout:{onm3:{main:{入力:{x:0,y:0}, sink:{x,y}}}}
        }, "配線")""", {"x": x, "y": y, "repeated": repeated})

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        data = download.value.path().read_bytes()
        assert "wireRoutes" not in json.loads(data)["layout"]
        return data

    def check(index=0):
        wire = page.locator(f'#wires path[data-source="入力"][data-target="sink"][data-input-index="{index}"]')
        path = wire.get_attribute("d")
        assert path.startswith("M") and "L" in path and "C" not in path, path
        assert wire.evaluate(r"""edge => {
          if (edge.classList.contains("routed")) return false;
          const {source, target, inputIndex} = edge.dataset;
          const card = id => document.querySelector('#nodes .node[data-id="' + id + '"]');
          const a = card(source), b = card(target);
          const matrix = edge.getScreenCTM();
          const points = edge.getAttribute("d").slice(1).split("L").map(pair => {
            const p = pair.trim().split(/\s+/).map(Number);
            if (p.length !== 2 || !p.every(Number.isFinite)) throw Error(pair);
            return new DOMPoint(...p).matrixTransform(matrix);
          });
          const hits = (pin, distance) => {
            const box = pin.getBoundingClientRect();
            const p = edge.getPointAtLength(distance).matrixTransform(matrix);
            return box.left <= p.x && p.x <= box.right && box.top <= p.y && p.y <= box.bottom;
          };
          if (!hits(a.querySelector(".pin.out"), 0) ||
              !hits(b.querySelector('.pin[data-index="' + inputIndex + '"]'), edge.getTotalLength()))
            return false;
          // Exit right and enter from the left, even when the target is behind the source.
          if (points[1].x <= points[0].x || points.at(-1).x <= points.at(-2).x) return false;
          const boxes = [a.getBoundingClientRect(), b.getBoundingClientRect()];
          for (let i = 1; i < points.length; ++i) {
            const p = points[i-1], q = points[i];
            if ((p.x === q.x) === (p.y === q.y)) return false;
            // Allow subpixel CSS rounding at the card border.
            if (boxes.some(r => Math.max(p.x,q.x) > r.left + .1 && Math.min(p.x,q.x) < r.right - .1 &&
                                Math.max(p.y,q.y) > r.top + .1 && Math.min(p.y,q.y) < r.bottom - .1))
              return false;
          }
          return true;
        }"""), path
        return path

    # Normal, reverse, level, narrow gap and vertically aligned pins.
    for x, y in [(360, 130), (-340, -180), (340, 0), (-340, 0), (179, -60), (174, 160)]:
        load(x, y)
        before = snapshot()
        path = check()
        if y == 0 and x > 0:
            assert path.count("L") == 1, path
        page.click("#in")
        assert check() == path
        assert snapshot() == before

    load(360, -125, repeated=True)
    assert check(0) != check(1)
    load(360, 130)
    before = snapshot()
    original = check()
    saved = save()
    page.click("#lang")
    page.click("#out")
    assert check() == original
    assert snapshot() == before
    box = page.locator('#nodes .node[data-id="sink"]').bounding_box()
    page.mouse.move(box["x"] + 50, box["y"] + 35)
    page.mouse.down()
    page.mouse.move(box["x"] + 65, box["y"] - 50, steps=4)
    page.mouse.up()
    moved = check()
    assert moved != original
    assert page.evaluate("undo.length === 1 && !project.layout.wireRoutes")
    page.click("#undo")
    assert check() == original and save() == saved
    page.click("#redo")
    assert check() == moved
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs") == {"sink": 42}
    assert check() == moved
    assert not errors, errors
    browser.close()
    print("OK: automatic diagram wires, pin geometry, zoom, history and save")
