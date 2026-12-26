"""Check actual SVG data paths around expanded frames in offline Chromium."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def edge(source, target, index):
        return page.locator(f'#wires path[data-source="{source}"][data-target="{target}"]'
                            f'[data-input-index="{index}"]')

    def inspect(frame, wire, toggle, expected):
        saved = save()
        before = snapshot()
        original = wire.get_attribute("d")
        assert "L" in original and "C" not in original and not page.locator("#wires .frameDetour").count()
        toggle.click()

        def check_path():
            assert wire.evaluate("e => e.classList.contains('frameDetour')")
            # Compare in screen space, including the current world zoom and pan.
            # Sampling at half a diagram unit checks bends as well as endpoints.
            assert wire.evaluate("""(path, id) => {
                const box = document.querySelector('#nodes [data-id="' + id + '"]').getBoundingClientRect();
                const matrix = path.getScreenCTM(), length = path.getTotalLength();
                if (!Number.isFinite(length) || !length) return false;
                const at = d => path.getPointAtLength(d).matrixTransform(matrix);
                const {source, target, inputIndex} = path.dataset;
                const hitsPin = (point, nodeId, selector) => {
                    const pin = document.querySelector('#nodes [data-id="' + nodeId + '"] ' + selector);
                    const r = pin.getBoundingClientRect();
                    return point.x >= r.left && point.x <= r.right &&
                           point.y >= r.top && point.y <= r.bottom;
                };
                if (!hitsPin(at(0), source, '.pin.out') ||
                    !hitsPin(at(length), target, '.pin[data-index="' + inputIndex + '"]')) return false;
                for (let d = 0; d <= length; d += 0.5) {
                    const {x, y} = at(d);
                    if (x > box.left && x < box.right && y > box.top && y < box.bottom)
                        return false;
                }
                return true;
            }""", frame), wire.get_attribute("d")
            for role in ("source", "target"):
                related = page.locator(f'#wires path[data-{role}="{frame}"]')
                assert related.count()
                assert related.evaluate_all("xs => xs.every(x => !x.classList.contains('frameDetour'))")

        check_path()
        assert run() == expected
        check_path()
        assert snapshot() == before
        assert save() == saved
        toggle.click()
        assert wire.get_attribute("d") == original
        assert not page.locator("#wires .frameDetour").count()
        assert snapshot() == before

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="bilingual")
        original = page.evaluate("project")
        wire = edge("gain", "scaled", 1)
        toggle = page.locator('#nodes [data-id="sample"] .caseExpand')
        expected = {"show_value": 42, "show_length": 4, "show_bytes": 12}
        inspect("sample", wire, toggle, expected)

        # An explicit waypoint inside the expanded rectangle must be respected.
        page.evaluate("""doc => {
            doc.layout.wireRoutes = {main:{[JSON.stringify(['gain','scaled',1])]:[{x:310,y:130}]}};
            load(doc, "手動経路");
        }""", original)
        saved = save()
        before = snapshot()
        toggle.click()
        assert wire.evaluate("e => e.classList.contains('routed') && !e.classList.contains('frameDetour')")
        assert "L310 130" in wire.get_attribute("d")
        assert run() == expected
        toggle.click()
        assert snapshot() == before
        assert save() == saved

        # An independent fan-out from the same source as the For count.
        page.select_option("#example", label="early_exit")
        page.evaluate("""() => {
            const doc = structuredClone(project);
            doc.graph.nodes.push({id:"maximum", op:"display", inputs:["count"]});
            doc.layout.onm3 = {main:{maximum:{x:468,y:396}}};
            load(doc, "反復上限");
        }""")
        inspect("loop", edge("count", "maximum", 0),
                page.locator('#nodes [data-id="loop"] .loopExpand'),
                {"maximum": 5, "history": [3, 4, 5], "completed": 3, "final": 5})

    # Force a second obstacle across the shorter lane. Check both directions
    # and exact pin positions on the same SVG paths used by the editor.
    geometry = page.evaluate("""() => {
        const frame = {id:"frame", left:100, top:100, right:400, bottom:300};
        const cases = [
            ["reverse", 500, 150, 0, 150, {left:180, top:55, right:270, bottom:95}],
            ["down", 195, 0, 195, 400, {left:70, top:150, right:95, bottom:250}],
            ["up", 305, 400, 305, 0, {left:405, top:150, right:435, bottom:250}],
            ["forward", 0, 250, 500, 250, {left:180, top:305, right:270, bottom:345}],
        ];
        return cases.map(([label, x, y, u, v, obstacle]) => {
            const edge = path(x, y, u, v, "");
            try {
                avoidExpandedFrame(edge, {...frame, obstacles:[{id:"near", ...obstacle}]},
                                   x, y, u, v);
                const length = edge.getTotalLength();
                const a = edge.getPointAtLength(0), b = edge.getPointAtLength(length);
                if (!edge.classList.contains("frameDetour") || !Number.isFinite(length) ||
                    a.x !== x || a.y !== y || b.x !== u || b.y !== v)
                    return [label, "endpoints or missing detour", edge.getAttribute("d")];
                for (let d = 0; d <= length; d += 0.5) {
                    const p = edge.getPointAtLength(d);
                    for (const r of [frame, obstacle]) {
                        if (p.x >= r.left && p.x <= r.right && p.y >= r.top && p.y <= r.bottom)
                            return [label, "intersection", p.x, p.y, edge.getAttribute("d")];
                    }
                }
                return null;
            } finally {
                edge.remove();
            }
        }).filter(Boolean);
    }""")
    assert not geometry, geometry
    assert not errors, errors
    browser.close()
    print("OK: ja/en frame detours, SVG geometry, manual routes, collapse and save")
