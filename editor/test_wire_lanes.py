"""Exercise distinct vertical lanes and unchanged crossing, branch and manual routes."""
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

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="bilingual")

    def path(source, target, index=0):
        return page.locator(f'#wires path[data-source="{source}"][data-target="{target}"]'
                            f'[data-input-index="{index}"]')

    def geometry(line):
        return line.get_attribute("d")

    def lane(source, target, index, x, y, u, v):
        line = path(source, target, index)
        assert not line.evaluate("e => e.classList.contains('routed')")
        data = geometry(line)
        points = [tuple(map(float, point.split())) for point in data[1:].split("L")]
        assert points[0] == (x, y) and points[-1] == (u, v), data
        assert len(points) == 4 and points[1][1] == y and points[2][1] == v, data
        middle = points[1][0]
        assert x < middle == points[2][0] < u, data
        return middle, line.evaluate("e => parseFloat(getComputedStyle(e).strokeWidth)")

    def separated(left, right):
        a, width = left
        b, other = right
        # The two strokes must leave a visible gap, not just distinct center lines.
        assert abs(a - b) > (width + other) / 2, (left, right)

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo])")

    def check_example():
        # In each pair the short climb overlaps the long descent from y=219 to 231.
        lanes = []
        for x, a, b, sink in [(414, "sample", "gain", "scaled"),
                              (654, "scaled", "offset", "corrected")]:
            short = lane(a, sink, 0, x, 231, x + 66, 219)
            long = lane(b, sink, 1, x, 91, x + 66, 243)
            separated(short, long)
            lanes.extend([short, long])
        # Three branches from the text source must retain their common trunk.
        assert geometry(path("command", "sample")) == "M174 231 L240 231"
        assert geometry(path("command", "characters")) == "M174 231 L207 231 L207 371 L240 371"
        assert geometry(path("command", "bytes")) == "M174 231 L207 231 L207 511 L240 511"
        dots = page.locator("#wires .wireJunction").evaluate_all("""els => els.map(e =>
          [e.dataset.source, e.cx.baseVal.value, e.cy.baseVal.value])""")
        assert sorted(dots) == [["command", 207, 231], ["command", 207, 371]], dots
        return lanes

    original = page.evaluate("project")
    before = snapshot()
    initial = check_example()
    page.click("#lang")
    page.click("#in")
    assert check_example() == initial
    toggle = page.locator('#nodes .node[data-id="sample"] .caseExpand')
    toggle.click()
    expect(page.locator("#wires path.frameDetour")).to_have_count(1)
    assert path("gain", "scaled", 1).evaluate("e => e.classList.contains('frameDetour')")
    # The two downstream lanes shift by the expanded width (470 - 174).
    # Both still need distinct straight runs in the gap to the next card.
    separated(lane("scaled", "corrected", 0, 950, 231, 1016, 219),
              lane("offset", "corrected", 1, 950, 91, 1016, 243))
    toggle.click()
    assert check_example() == initial
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs") == {"show_value": 42, "show_length": 4, "show_bytes": 12}
    assert check_example() == initial
    assert snapshot() == before

    # User waypoints have precedence. One explicit edge must not move the other.
    original["layout"]["wireRoutes"] = {"main": {'["gain","scaled",1]': [
        {"x": 447, "y": 91}, {"x": 447, "y": 243}]}}
    page.evaluate("doc => load(doc, '手動経路')", original)
    before = snapshot()
    manual = path("gain", "scaled", 1)
    assert manual.evaluate("e => e.classList.contains('routed')")
    assert geometry(manual) == "M414 91 L447 91 L447 243 L480 243"
    assert geometry(path("sample", "scaled")) == "M414 231 L447 231 L447 219 L480 219"
    assert snapshot() == before

    # Crossing at a point differs from sharing a vertical segment.
    page.evaluate("""() => load({
      schema_version:2, subgraphs:[], graph:{nodes:[
        {id:"left", op:{constant:1}}, {id:"top", op:{constant:2}},
        {id:"straight", op:"display", inputs:["left"]},
        {id:"bottom", op:"display", inputs:["top"]}
      ]}, layout:{onm3:{main:{
        left:{x:0, y:0}, top:{x:0, y:-180},
        straight:{x:500, y:0}, bottom:{x:500, y:180}
      }}}
    }, "交差")""")
    assert geometry(path("left", "straight")) == "M174 46 L500 46"
    assert geometry(path("top", "bottom")) == "M174 -134 L337 -134 L337 226 L500 226"
    expect(page.locator("#wires .wireJunction")).to_have_count(0)
    # If a shared trunk itself competes with another source, move all of its
    # branches together, along with the marker. Disjoint runs stay centered.
    page.evaluate("""() => {
      const doc = clone(project);
      const positions = doc.layout.onm3.main;
      positions.straight.y = 60;
      positions.far = {x:500, y:330};
      positions.extra = {x:0, y:470};
      positions.last = {x:500, y:530};
      doc.graph.nodes.push(
        {id:"far", op:"display", inputs:["left"]},
        {id:"extra", op:{constant:3}}, {id:"last", op:"display", inputs:["extra"]});
      load(doc, "分岐");
    }""")
    short = lane("left", "straight", 0, 174, 46, 500, 106)
    assert short == lane("left", "far", 0, 174, 46, 500, 376)
    separated(short, lane("top", "bottom", 0, 174, -134, 500, 226))
    assert lane("extra", "last", 0, 174, 516, 500, 576)[0] == 337
    dot = page.locator("#wires .wireJunction")
    expect(dot).to_have_count(1)
    assert dot.evaluate("e => [e.dataset.source, e.cx.baseVal.value, e.cy.baseVal.value]") == [
        "left", short[0], 106]
    assert not errors, errors
    browser.close()
    print("OK: separate automatic vertical wires, crossings, branches, frames, manual routes and run")
