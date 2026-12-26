"""Move free-layout controls and indicators in the offline editor without changing their data."""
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
fixture = {
    "schema_version": 2, "subgraphs": [],
    "graph": {"nodes": [
        {"id": "value", "op": {"constant": 42}},
        {"id": "note", "op": {"constant": "未測定"}},
        {"id": "result", "op": "display", "inputs": ["value"]},
    ]},
    "layout": {
        "onm3": {"main": {"value": {"x": 22, "y": 88}}},
        "panelPositions": {"main": {
            "value": {"x": 64, "y": 64}, "note": {"x": 448, "y": 64},
            "result": {"x": 832, "y": 64},
        }},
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
    panel = page.locator("#dashboard")
    numeric = panel.locator('[data-input="value"] input[type="number"]')
    note = panel.locator('[data-input="note"] textarea')
    output = panel.locator('[data-output="result"] output')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def card(key):
        return panel.locator(f'.dash-field[data-input="{key}"], .dash-card[data-output="{key}"]')

    def handle(key):
        return card(key).locator(":scope > button.panelMove")

    def verify(key, x, y):
        saved = page.evaluate("key => project.layout.panelPositions.main[key]", key)
        assert (saved["x"], saved["y"]) == (x, y), saved
        displayed = card(key).evaluate("""c => {
            const body = c.closest(".dash-body"), r = body.getBoundingClientRect();
            const box = c.getBoundingClientRect();
            return [box.left - r.left + body.scrollLeft, box.top - r.top + body.scrollTop];
        }""")
        assert abs(displayed[0] - x) <= 1 and abs(displayed[1] - y) <= 1, displayed

    def drag(key, dx, dy, cancel=False):
        rect = handle(key).bounding_box()
        x, y = rect["x"] + rect["width"] / 2, rect["y"] + rect["height"] / 2
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x + dx, y + dy, steps=5)
        if cancel:
            page.keyboard.press("Escape")
        page.mouse.up()

    def check_busy():
        # Hold the real worker's first request until both input gestures have
        # been tried. This avoids races with a very short offline computation.
        page.evaluate("""() => {
            const send = Worker.prototype.postMessage;
            Worker.prototype.postMessage = function(...args) {
                window.startPanelJob = () => send.apply(this, args);
            };
            try { $("dashRun").click(); } finally { Worker.prototype.postMessage = send; }
        }""")
        assert page.evaluate("!!job")
        before = snapshot()
        if handle("value").is_visible():
            drag("value", 32, 32)
            handle("value").dispatch_event("keydown", {"key": "ArrowDown"})
        assert snapshot() == before
        verify("value", 64, 64)
        page.evaluate("startPanelJob()")
        page.wait_for_function("!job")
        expect(output).to_have_text("42")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '移動 / Move')", fixture)
        page.click("#front")
        expect(panel.locator(".freePanel")).to_be_visible()
        for key in ("value", "note", "result"):
            expect(handle(key)).to_be_visible()
        labels.add(handle("value").evaluate("b => b.getAttribute('aria-label') || b.title || b.innerText"))
        before = snapshot()
        page.click("#dashFree")
        expect(panel.locator("button.panelMove:visible")).to_have_count(0)
        page.click("#dashFree")
        assert snapshot() == before
        check_busy()

        before = snapshot()
        drag("value", 0, 0)
        drag("value", 5, -4)
        drag("value", 384, 0)  # Occupied by the text input.
        drag("value", 32, 48, cancel=True)
        note.dispatch_event("compositionstart")
        drag("value", 32, 48)
        handle("value").dispatch_event("keydown", {"key": "ArrowRight", "isComposing": True})
        note.dispatch_event("compositionend")
        assert snapshot() == before
        verify("value", 64, 64)
        verify("note", 448, 64)

        drag("value", 47, 36)
        verify("value", 112, 96)
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        expect(output).to_have_text("42")
        moved = page.evaluate("project")
        page.click("#diagram")
        page.click("#undo")
        assert page.evaluate("project") == fixture
        page.click("#redo")
        assert page.evaluate("project") == moved
        page.click("#front")
        verify("value", 112, 96)
        page.click("#dashRun")
        page.wait_for_function("!job")
        expect(output).to_have_text("42")

        draft = "計測中 / Recording 🧪"
        numeric.fill("73")
        note.fill(draft)
        drag("result", 81, 93)
        verify("result", 912, 160)
        assert page.evaluate("undo.length") == 2
        for key, x, y in [("ArrowDown", 448, 80), ("ArrowRight", 464, 80),
                          ("ArrowUp", 464, 64), ("ArrowLeft", 448, 64)]:
            handle("note").press(key)
            verify("note", x, y)
        assert page.evaluate("undo.length") == 6
        expect(numeric).to_have_value("73")
        expect(note).to_have_value(draft)
        expect(output).to_have_text("42")
        assert page.evaluate("result.outputs") == {"result": 42}
        assert page.evaluate("project.graph") == fixture["graph"]
        assert page.evaluate("project.layout.onm3") == fixture["layout"]["onm3"]

        page.click("#dashRun")
        page.wait_for_function("!job")
        expect(output).to_have_text("73")
        assert page.evaluate("undo.length") == 7
        page.click("#diagram")
        with page.expect_download() as download:
            page.click("#save")
        data = download.value.path().read_bytes()
        saved = json.loads(data)["layout"]
        assert saved["onm3"] == fixture["layout"]["onm3"]
        assert saved["panelPositions"]["main"] == {
            "value": {"x": 112, "y": 96}, "note": {"x": 448, "y": 64},
            "result": {"x": 912, "y": 160},
        }
        page.set_input_files("#file", {"name": "移動-" + lang + ".onm",
                                       "mimeType": "application/json", "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg="移動-" + lang)
        page.click("#front")
        verify("value", 112, 96)
        verify("result", 912, 160)
        expect(note).to_have_value(draft)
        expect(numeric).to_have_value("73")
        page.click("#diagram")

    # Moving one previously automatic card must not renumber its neighbors.
    old = json.loads(json.dumps(fixture))
    del old["layout"]["panelPositions"]
    page.evaluate("old => load(old, 'Auto')", old)
    page.click("#front")
    page.click("#dashFree")
    drag("value", 0, 240)
    verify("value", 16, 256)
    verify("note", 320, 16)
    verify("result", 624, 16)
    page.click("#diagram")
    page.click("#undo")
    assert page.evaluate("project") == old
    # Non-grid positions can occur in manually edited documents.
    old["layout"]["panelPositions"] = {"main":{"value":{"x":23,"y":24}}}
    page.evaluate("old => load(old, 'Manual')", old)
    page.click("#front")
    before = snapshot()
    handle("value").click()
    drag("value", 1, -1)
    assert snapshot() == before
    verify("value", 23, 24)
    # A hand-edited draft may contain two identical positions. Keep the
    # displaced neighbor visible in the same place when the first moves.
    old["layout"]["panelPositions"]["main"] = {
        "value":{"x":16,"y":16}, "note":{"x":16,"y":16,"keep":"注釈"},
        "result":{"x":832,"y":64},
    }
    page.evaluate("old => load(old, 'Overlapping')", old)
    assert card("note").evaluate("e => e.offsetTop") == 240
    drag("value", 336, 0)
    verify("value", 352, 16)
    verify("note", 16, 240)
    assert page.evaluate("project.layout.panelPositions.main.note.keep") == "注釈"
    assert len(labels) == 2 and all(labels), labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en panel drag, snap, collision, Escape, IME, worker, arrows, drafts, outputs, undo and save")
