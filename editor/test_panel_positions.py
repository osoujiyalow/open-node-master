"""Exercise free front panel placement and legacy layouts against the offline editor."""
import json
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
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    panel = page.locator("#dashboard")
    body = panel.locator(".dash-body")
    free = panel.locator(".dash-body.freePanel")
    toggle = panel.locator("#dashFree")
    tabs = panel.locator("#dashTabs")
    palette = page.locator("#panelPalette")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def positions():
        return page.evaluate("project.layout.panelPositions?.main ?? {}")

    def card(key):
        return panel.locator(f'[data-input="{key}"], [data-output="{key}"]')

    def geometry(key):
        # Compare the rendered layout in the scrollable panel's coordinate space.
        return card(key).evaluate("""item => {
            const host = item.closest(".dash-body"), r = host.getBoundingClientRect();
            const c = item.getBoundingClientRect();
            return {x:c.left-r.left+host.scrollLeft, y:c.top-r.top+host.scrollTop,
                    w:c.width, h:c.height};
        }""")

    def verify(key, x, y):
        assert positions()[key] == {"x": x, "y": y}, positions()
        box = geometry(key)
        assert abs(box["x"] - x) <= 1 and abs(box["y"] - y) <= 1, box
        assert box["w"] > 0 and box["h"] > 0

    def place(kind, x, y):
        box = body.bounding_box()
        page.mouse.click(box["x"] + x, box["y"] + y, button="right")
        expect(palette).to_be_visible()
        palette.locator(f'[data-panel-key="{kind}"]').click()
        expect(palette).to_be_hidden()
        return page.evaluate("nodes().at(-1).id")

    def run():
        page.click("#dashRun")
        page.wait_for_function("!job")
        expect(card(display).locator("output")).to_have_text("42")

    # Old files remain in their original layout. Switching views is not an edit.
    page.click("#front")
    expect(free).to_have_count(0)
    before = snapshot()
    toggle.click()
    expect(free).to_be_visible()
    assert not positions() and snapshot() == before
    field = panel.locator("textarea").first
    field.dispatch_event("compositionstart")
    toggle.evaluate("b => b.click()")
    body.dispatch_event("contextmenu", {"button": 2})
    expect(free).to_be_visible()
    expect(palette).to_be_hidden()
    field.dispatch_event("compositionend")
    assert snapshot() == before
    tabs.click()
    expect(toggle).to_have_attribute("aria-pressed", "false")
    expect(panel.locator(".dash-body.tabbed")).to_be_visible()
    expect(free).to_have_count(0)
    toggle.click()
    expect(free).to_be_visible()
    expect(tabs).to_have_attribute("aria-pressed", "false")
    toggle.click()
    assert snapshot() == before
    # Automatic layout keeps the old palette behavior.
    place("number", 8, 195)
    assert not positions()
    page.click("#diagram")
    page.click("#undo")
    page.click("#front")
    # A keyboard invocation has no pointing location to persist.
    toggle.click()
    panel.press("Shift+F10")
    palette.locator('[data-panel-key="number"]').click()
    assert not positions()
    page.click("#diagram")
    page.click("#undo")
    assert not positions()

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", index=1)
        page.click("#front")
        labels.add(toggle.inner_text())
        expect(free).to_be_visible()
        assert not positions()
        first = place("number", 357, 139)
        verify(first, 352, 144)
        # Click just outside the first control, so the requested rectangles overlap.
        second = place("text", 325, 139)
        a, b = geometry(first), geometry(second)
        assert (a["x"] + a["w"] <= b["x"] or b["x"] + b["w"] <= a["x"] or
                a["y"] + a["h"] <= b["y"] or b["y"] + b["h"] <= a["y"]), (a, b)
        verify(first, 352, 144)
        assert second in positions()
        before_display = page.evaluate("project")
        display = place("display", 1029, 445)
        verify(display, 1024, 448)
        placed = page.evaluate("project")
        assert page.evaluate("undo.length") == 3
        page.click("#diagram")
        page.click("#undo")
        assert page.evaluate("project") == before_display
        page.click("#redo")
        assert page.evaluate("project") == placed
        page.click("#front")
        expect(free).to_be_visible()
        card(first).locator('input[type="number"]').fill("42")
        note = "測定開始 / Start 🧪"
        card(second).locator("textarea").fill(note)
        page.click("#diagram")
        page.click("#fit")
        page.click(f'#nodes .node[data-id="{first}"] > .pin.out')
        page.click(f'#nodes .node[data-id="{display}"] > .pin[data-index="0"]')
        page.click("#front")
        run()
        verify(first, 352, 144)
        verify(display, 1024, 448)
        saved_positions = positions()
        page.click("#split")
        assert positions() == saved_positions
        # In the narrow paired view a redraw must keep the scrolled viewport.
        body.evaluate("b => b.scrollTo(336, 0)")
        assert body.evaluate("b => b.scrollLeft") == 336
        run()
        assert body.evaluate("b => b.scrollLeft") == 336
        page.click("#diagram")
        with page.expect_download() as download:
            page.click("#save")
        data = download.value.path().read_bytes()
        assert json.loads(data)["layout"]["panelPositions"]["main"] == saved_positions
        page.click(f'#nodes .node[data-id="{second}"]')
        page.keyboard.press("Delete")
        assert positions() == {k: v for k, v in saved_positions.items() if k != second}
        page.click("#undo")
        assert positions() == saved_positions

        page.set_input_files("#file", {"name": "配置-" + lang + ".onm",
                                       "mimeType": "application/json", "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg="配置-" + lang)
        page.click("#front")
        expect(free).to_be_visible()
        expect(card(second).locator("textarea")).to_have_value(note)
        run()
        assert positions() == saved_positions
        verify(display, 1024, 448)
        page.click("#diagram")

    # Preserve an unrelated draft if unknown layout data blocks an insertion.
    page.evaluate("""load({schema_version:2, graph:{nodes:[{id:"constant1", op:{constant:""}}]},
        layout:{panelPositions:{main:{constant2:"legacy"}}}}, "old")""")
    page.click("#front")
    toggle.click()
    card("constant1").locator("textarea").fill("未反映")
    before = snapshot()
    place("number", 624, 160)
    assert snapshot() == before
    expect(card("constant1").locator("textarea")).to_have_value("未反映")
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en free panel, legacy view, IME, snapping, collision, undo, removal, run and reload")
