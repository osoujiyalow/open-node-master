"""Distinguish automatic diagram branches from unrelated crossings in the offline editor."""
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
    circles = page.locator("#wires circle.wireJunction")

    def load(sinks, other=False, manual=False):
        nodes = [{"id": "入力", "op": {"constant": 7}}]
        positions = {"入力": {"x": 0, "y": 0}}
        if other:
            nodes.append({"id": "other", "op": {"constant": 2}})
            positions["other"] = {"x": 0, "y": -180}
        for name, x, y in sinks:
            inputs = ["other" if other and name == "lower" else "入力"]
            repeated = name == "double"
            nodes.append({"id": name, "op": "add" if repeated else "display",
                          "inputs": inputs * (2 if repeated else 1)})
            positions[name] = {"x": x, "y": y}
        layout = {"onm3": {"main": positions}}
        if manual:
            layout["wireRoutes"] = {"main": {'["入力","lower",0]': [
                {"x": 337, "y": 46}, {"x": 337, "y": 226}]}}
        project = {"schema_version": 2, "graph": {"nodes": nodes}, "subgraphs": [], "layout": layout}
        page.evaluate("doc => load(doc, '分岐点')", project)
        assert page.evaluate("project") == project

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def check(*expected):
        # Retain duplicate markers in the comparison. Verify screen alignment after zoom.
        actual = circles.evaluate_all("""dots => dots.map(dot => {
          const x = dot.cx.baseVal.value, y = dot.cy.baseVal.value;
          const rect = dot.getBoundingClientRect();
          const p = new DOMPoint(x,y).matrixTransform(document.getElementById("wires").getScreenCTM());
          if (!rect.width || !rect.height || Math.abs(rect.left + rect.width/2 - p.x) > 0.1 ||
              Math.abs(rect.top + rect.height/2 - p.y) > 0.1)
            throw Error("Missing or misaligned junction");
          return [dot.dataset.source,x,y];
        })""")
        assert sorted(actual) == sorted([["入力", x, y] for x, y in expected]), actual

    pair = [("straight", 500, 0), ("lower", 500, 180)]
    load(pair, other=True)
    # Two independent wires cross at (337,46). Rewire just the lower display.
    horizontal = page.locator('#wires path[data-target="straight"]')
    lower = page.locator('#wires path[data-target="lower"]')
    assert horizontal.get_attribute("d") == "M174 46 L500 46"
    assert "L337 -134 L337 226" in lower.get_attribute("d")
    check()
    original = save()
    page.evaluate('connect(node("lower"), 0, "入力")')
    check((337, 46))
    assert page.evaluate("undo.length === 1 && !project.layout.wireRoutes")
    page.click("#undo")
    check()
    assert save() == original
    page.click("#redo")
    check((337, 46))
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs") == {"straight": 7, "lower": 7}
    check((337, 46))

    # The identical path through explicit waypoints is outside automatic routing.
    load(pair, manual=True)
    assert lower.evaluate("p => p.classList.contains('routed')")
    assert "L337 46 L337 226" in lower.get_attribute("d")
    check()

    # Distinct input slots on one node are separate destinations.
    load([("double", 426, 0)])
    assert page.locator('#wires path[data-target="double"]').count() == 2
    check((300, 46))

    # Two horizontal branches and one vertical split. The first point is
    # shared by several pairs, and must be drawn exactly once in either order.
    sinks = [("high", 426, -150), ("near", 426, 130), ("far", 426, 260),
             ("upper", 646, -310), ("bottom", 646, 400)]
    for order in (sinks, sinks[::-1]):
        load(order)
        before = snapshot()
        saved = save()
        points = [(300, 46), (410, 46), (300, 176)]
        check(*points)
        page.click("#in")
        check(*points)
        page.click("#lang")
        check(*points)
        assert snapshot() == before
        assert save() == saved

    assert not errors, errors
    browser.close()
    print("OK: automatic wire junctions, crossings, repeated inputs, manual routes, zoom and history")
