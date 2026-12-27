"""Scenario 12.1. Check the default workspace; user familiarity is measured separately."""
from math import isclose
from pathlib import Path
import re
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 940})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    canvas = page.locator("#canvas")
    panel = page.locator("#dashboard")

    def snapshot():
        return page.evaluate("str([project, name, scope, [...selected], dirty, undo, redo])")

    def center():
        return canvas.evaluate("""c => [(c.clientWidth/2 - dx)/scale,
            (c.clientHeight/2 - dy)/scale, scale]""")

    def wiring():
        return page.locator("#wires path[data-source]").evaluate_all("""paths => paths.map(p =>
            [p.dataset.source, p.dataset.target, p.dataset.inputIndex, p.getAttribute('d')])""")

    def blank(area, selector):
        point = area.evaluate("""(a, selector) => {
            const b = a.getBoundingClientRect();
            for (let y = b.top + 20; y < b.bottom - 20; y += 20)
                for (let x = b.left + 20; x < b.right - 20; x += 20)
                    if (document.elementFromPoint(x,y)?.matches(selector)) return [x,y];
        }""", selector)
        assert point, selector
        return point

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        expect(page.locator("#diagram")).to_have_attribute("aria-pressed", "true")
        expect(panel).to_be_hidden()
        expect(canvas).to_be_visible()
        labels = [
            ("run", "実行", "Run"), ("toolbarStop", "停止", "Stop"),
            ("toolbarPause", "一時停止", "Pause"), ("diagram", "配線図", "Diagram"),
            ("front", "操作パネル", "Front panel"), ("split", "並べて表示", "Side by side"),
        ]
        for name, ja, en in labels:
            control = page.locator("#" + name)
            expect(control).to_have_accessible_name(re.compile(ja if lang == "ja" else en, re.I))
            expect(control).to_be_in_viewport(ratio=1)
            idle = name in ("toolbarStop", "toolbarPause")
            expect(control).to_be_enabled(enabled=not idle)
            if not idle:
                control.click(trial=True)
        expect(page.locator("#paletteTitle")).to_be_in_viewport(ratio=1)
        expect(page.locator("#palette button").first).to_be_in_viewport(ratio=1)
        initial = snapshot()
        paths = wiring()
        assert paths
        x, y = blank(canvas, "#canvas, #world, #nodes, #wires")
        page.mouse.click(x, y, button="right")
        for kind in ("constant", "display", "add", "subtract", "for_loop", "while_loop"):
            expect(page.locator(f'#diagramPalette [data-palette-key="{kind}"]')).to_be_in_viewport(ratio=1)
        search = page.locator("#diagramSearch")
        search.fill("数値" if lang == "ja" else "Math")
        math_group = page.locator("#diagramResults").get_by_role(
            "group", name="数値" if lang == "ja" else "Math", exact=True)
        expect(math_group.locator('[data-palette-key="add"]')).to_be_visible()
        page.keyboard.press("Escape")
        expect(page.locator("#menu")).to_be_hidden()

        start = center()
        page.mouse.move(x, y)
        page.mouse.wheel(0, -100)
        page.wait_for_function("s => scale > s", arg=start[2])
        zoomed = center()
        x, y = blank(canvas, "#canvas, #world, #nodes, #wires")
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x + 34, y + 26, steps=4)
        page.mouse.up()
        moved = center()
        assert moved[2] == zoomed[2] and all(abs(moved[i] - zoomed[i]) > 1 for i in (0, 1))
        assert snapshot() == initial

        for view in ("front", "split", "diagram", "split", "front", "diagram"):
            page.click("#" + view)
            expect(page.locator("#" + view)).to_have_attribute("aria-pressed", "true")
            if view == "front":
                expect(panel).to_be_visible()
                page.mouse.click(*blank(panel.locator(".dash-body"), ".dash-body, .dash-inputs, .dash-outputs, .dash-grid"), button="right")
                for kind in ("number", "display"):
                    expect(page.locator(f'#panelPalette [data-panel-key="{kind}"]')).to_be_in_viewport()
                page.keyboard.press("Escape")
                expect(page.locator("#panelPalette")).to_be_hidden()
            else:
                expect(canvas).to_be_visible()
                if view == "split":
                    expect(panel).to_be_visible()
                    a, b = sorted((panel.bounding_box(), canvas.bounding_box()), key=lambda r: r["x"])
                    assert a["x"] + a["width"] <= b["x"] + 1, (a, b)
                else:
                    expect(panel).to_be_hidden()
                after = center()
                assert all(isclose(a, b, abs_tol=1e-6) for a, b in zip(moved, after)), (view, moved, after)
                assert wiring() == paths
            assert snapshot() == initial
        print(f"OK {lang}: default controls, both palettes, pan, zoom, view switching and wiring")
    assert not errors, errors
    browser.close()
