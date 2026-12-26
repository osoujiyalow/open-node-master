"""Exercise wire hit testing and source-specific debugger actions in offline Chromium."""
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

project = {
    "schema_version": 2, "subgraphs": [],
    "graph": {"nodes": [
        {"id": "温度", "op": {"constant": 23}},
        {"id": "gain", "op": {"constant": 4}},
        {"id": "straight", "op": "display", "inputs": ["温度"]},
        {"id": "lower", "op": "display", "inputs": ["温度"]},
        {"id": "other", "op": "display", "inputs": ["gain"]},
    ]},
    "layout": {"onm3": {"main": {
        "温度": {"x": 0, "y": 0}, "gain": {"x": 0, "y": -180},
        "straight": {"x": 520, "y": 0}, "lower": {"x": 520, "y": 170},
        "other": {"x": 680, "y": 340},
    }}},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    menu = page.locator("#menu")
    palette = menu.locator("#diagramPalette")
    probe = menu.locator('[data-action="probe"]')
    stop = menu.locator('[data-action="breakpoint"]')

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo])")

    def screen(x, y):
        # Opening the debugger can refit the diagram. Recompute the actual pointer each time.
        return page.evaluate("""([x,y]) => {
            const p = new DOMPoint(x,y).matrixTransform($("wires").getScreenCTM());
            const target = document.elementFromPoint(p.x,p.y);
            if (!target?.closest("#canvas") || target.closest(".node")) throw Error("Not on diagram");
            return [p.x,p.y];
        }""", [x, y])

    def open_wire(x, y, count=1):
        page.mouse.click(*screen(x, y), button="right")
        expect(menu).to_be_visible()
        expect(palette).to_have_count(0)
        expect(probe).to_have_count(count)
        expect(stop).to_have_count(count)

    def check_marks(probes, breaks):
        for collection, ids in (("probes", probes), ("breaks", breaks)):
            keys = page.evaluate("name => [...dbg[name].keys()].sort()", collection)
            assert keys == page.evaluate("ids => ids.map(id => debugKey(null,id)).sort()", ids), keys
        assert page.evaluate("!job && !dbg.worker")

    page.evaluate("p => load(p, '配線')", project)
    before = snapshot()
    # Composition must suppress even a right-click aimed directly at the SVG path.
    search = page.locator("#search")
    search.dispatch_event("compositionstart")
    x, y = screen(260, 46)
    page.locator('#wires path[data-target="straight"]').dispatch_event(
        "contextmenu", {"button": 2, "clientX": x, "clientY": y})
    expect(menu).to_be_hidden()
    search.dispatch_event("compositionend")
    check_marks([], [])
    page.mouse.click(*screen(260, 126), button="right")
    expect(palette).to_be_visible()
    page.keyboard.press("Escape")
    expect(menu).to_be_hidden()

    # The trunk covers two paths but represents a single source.
    open_wire(260, 46)
    expect(probe).to_contain_text("プローブ")
    expect(stop).to_contain_text("ブレークポイント")
    expect(probe).to_have_attribute("aria-checked", "false")
    probe.click()
    check_marks(["温度"], [])
    page.click("#lang")
    page.click("#in")
    open_wire(347, 150)
    expect(probe).to_contain_text("Remove probe")
    expect(stop).to_contain_text("Set breakpoint")
    expect(probe).to_have_attribute("aria-checked", "true")
    stop.click()
    check_marks(["温度"], ["温度"])
    open_wire(347, 46)
    expect(stop).to_have_attribute("aria-checked", "true")
    stop.click()
    check_marks(["温度"], [])

    # At a genuine crossing, no implicit selection of the top-painted path.
    open_wire(427, 46, 2)
    page.keyboard.press("F9")
    check_marks(["温度"], [])
    expect(menu).to_be_visible()
    for buttons in (probe, stop):
        assert sorted(buttons.evaluate_all("items => items.map(b => b.dataset.wireSource)")) == ["gain", "温度"]
    expect(menu.locator('[data-action="probe"][data-wire-source="温度"]')).to_have_attribute(
        "aria-checked", "true")
    expect(menu.locator('[data-action="probe"][data-wire-source="gain"]')).to_have_attribute(
        "aria-checked", "false")
    menu.locator('[data-action="breakpoint"][data-wire-source="gain"]').click()
    check_marks(["温度"], ["gain"])
    open_wire(427, 46, 2)
    menu.locator('[data-action="probe"][data-wire-source="温度"]').click()
    check_marks([], ["gain"])
    assert snapshot() == before

    # On a manually routed diagonal choose a point away from every automatic segment.
    project["layout"]["wireRoutes"] = {"main": {'["gain","other",0]': [
        {"x": 354, "y": -40}, {"x": 440, "y": 300}]}}
    page.evaluate("p => load(p, '手動経路')", project)
    before = snapshot()
    expect(page.locator('#wires path.routed[data-target="other"]')).to_have_count(1)
    open_wire(264, -87)
    probe.click()
    check_marks(["gain"], [])
    assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: wire debugger menu, fan-out, crossings, IME, palette, zoom and manual routes")
