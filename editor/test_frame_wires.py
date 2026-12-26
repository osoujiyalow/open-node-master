"""Verify the outer terminals of expanded structures in the offline diagram."""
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

# A backward input, a backward output, two forward outputs and one manually
# routed output. Expansion changes the displayed positions on the right.
manual = [{"x": 598, "y": 331}, {"x": 663, "y": 378}]
positions = {"cmd": (330, 75), "条件": (0, 0), "left": (-310, 86),
             "above": (500, -160), "below": (500, 198), "manual": (500, 365)}
fixture = {
    "schema_version": 2, "subgraphs": [],
    "graph": {"nodes": [
        {"id": "cmd", "op": {"constant": "測定"}},
        {"id": "条件", "op": {"case": {"arms": {"測定": 7}, "default": 0}}, "inputs": ["cmd"]},
        *[{"id": key, "op": "display", "inputs": ["条件"]}
          for key in ("left", "above", "below", "manual")],
    ]},
    "layout": {
        "onm3": {"main": {key: {"x": x, "y": y} for key, (x, y) in positions.items()}},
        "wireRoutes": {"main": {'["条件","manual",0]': manual}},
    },
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo, scope])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def check(owner):
        # Derive expected edges from the active graph, including every input
        # slot. Validate the actual SVG endpoints against the rendered pins.
        return page.evaluate(r"""owner => {
          const paths = [...document.querySelectorAll("#wires path[data-input-index]")];
          const card = id => [...document.querySelectorAll("#nodes .node")].find(n => n.dataset.id === id);
          const verified = [];
          for (const n of nodes()) {
            for (const [index, source] of (n.inputs || []).entries()) {
              if (!source || (source !== owner && n.id !== owner)) continue;
              const found = paths.filter(e => e.dataset.source === source && e.dataset.target === n.id &&
                Number(e.dataset.inputIndex) === index);
              const fail = message => {
                throw Error(source + " → " + n.id + "[" + index + "]: " + message);
              };
              if (found.length !== 1) fail("expected exactly one wire");
              const edge = found[0], data = edge.getAttribute("d");
              if (!data.startsWith("M") || !data.includes("L")) fail(data);
              const points = data.slice(1).split("L").map(s => {
                const p = s.trim().split(/\s+/).map(Number);
                if (p.length !== 2 || !p.every(Number.isFinite)) fail(data);
                return p;
              });
              const a = card(source), b = card(n.id);
              function hit(pin, distance) {
                const box = pin.getBoundingClientRect();
                const p = edge.getPointAtLength(distance).matrixTransform(edge.getScreenCTM());
                if (!box.width || !box.height || p.x < box.left || p.x > box.right ||
                    p.y < box.top || p.y > box.bottom) fail("missed pin: " + data);
              }
              hit(a.querySelector(".pin.out"), 0);
              hit(b.querySelector('.pin[data-index="' + index + '"]'), edge.getTotalLength());
              if (n.id === "manual") {
                if (!edge.classList.contains("routed") ||
                    !data.includes(" L598 331 L663 378 ")) fail(data);
                continue;
              }
              if (edge.classList.contains("routed")) fail("unexpected manual route");
              if (points[1][0] <= points[0][0] || points.at(-1)[0] <= points.at(-2)[0]) fail(data);
              for (let i = 1; i < points.length; ++i) {
                const [x, y] = points[i-1], [u, v] = points[i];
                if ((x === u) === (y === v)) fail(data);
              }
              verified.push([source, n.id, index, data]);
            }
          }
          if (!verified.some(([s]) => s === owner) || !verified.some(([,t]) => t === owner))
            throw Error("Both directions required: " + owner);
          return verified;
        }""", owner)

    def exercise(owner, kind):
        card = page.locator(f'#nodes .node[data-id="{owner}"]')
        toggle = card.locator(".loopExpand")
        original = save()
        before = snapshot()
        toggle.click()
        expect(card.locator(".loopExpand")).to_have_attribute("aria-expanded", "true")
        expect(page.locator(f'#nodes .{kind}[data-id="{owner}"]')).to_be_visible()
        paths = check(owner)
        page.click("#out")
        assert check(owner) == paths
        if kind == "inlineWhile":
            page.click("#run")
            page.wait_for_function("!job")
            assert page.evaluate("result?.outputs") == {"final": 5}, page.inner_text("#report")
            assert check(owner) == paths
        if owner == "条件":
            assert len(paths) == 4
            for source, target, _, path in paths:
                if source == "cmd" or target == "left":
                    assert path.count("L") >= 5, path
            # A visible junction belongs on the common trunk, not on the
            # manually routed output or an unrelated crossing.
            dots = page.locator('#wires .wireJunction[data-source="条件"]')
            assert dots.count() >= 1
            assert dots.evaluate_all("""dots => dots.every(dot => {
              const x = dot.cx.baseVal.value, y = dot.cy.baseVal.value;
              const edges = [...document.querySelectorAll('#wires path[data-source="条件"]:not(.routed)')];
              return edges.filter(edge => edge.isPointInStroke(new DOMPoint(x,y))).length >= 2;
            })""")
            page.click("#run")
            page.wait_for_function("!job")
            assert page.evaluate("result?.outputs") == {k: 7 for k in ("left", "above", "below", "manual")}
            assert check(owner) == paths
        assert snapshot() == before and save() == original
        toggle.click()
        expect(toggle).to_have_attribute("aria-expanded", "false")
        assert snapshot() == before and save() == original

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="early_exit")
        exercise("loop", "inlineFor")
        # Keep the stop-capable body and final output for While.
        example = page.evaluate("project")
        example["graph"]["nodes"] = [n for n in example["graph"]["nodes"]
                                     if n["id"] in ("seed", "loop", "final")]
        loop = next(n for n in example["graph"]["nodes"] if n["id"] == "loop")
        loop["op"] = {"while_loop": {"body": {"id": "step", "version": 1}, "max_iterations": 5}}
        loop["inputs"] = ["seed"]
        page.evaluate("doc => load(doc, 'While')", example)
        exercise("loop", "inlineWhile")
        page.select_option("#example", label="warmup")
        exercise("run", "inlineSequence")
        page.select_option("#example", label="bilingual")
        exercise("sample", "inlineCase")
        page.select_option("#example", label="conditional_regions")
        exercise("mode", "inlineBranch")
        exercise("guard", "inlineBranch")
        page.evaluate("doc => load(doc, '折返し')", fixture)
        exercise("条件", "inlineCase")

    assert not errors, errors
    browser.close()
    print("OK: ja/en expanded parent pins, orthogonal wires, return paths, branches, zoom and save")
