"""Scenario 12. Keep the free panel's scroll position per document and per view."""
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
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "入力", "op": {"constant": 42}},
        {"id": "output", "op": "display", "inputs": ["入力"]},
    ]},
    "subgraphs": [],
    "layout": {"panelPositions": {"main": {
        "入力": {"x": 400, "y": 352}, "output": {"x": 3008, "y": 2112},
    }}},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 940})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    free = page.locator("#dashboard .dash-body.freePanel")

    def snapshot():
        return page.evaluate("str([project, name, dirty, undo, redo, scope, [...selected]])")

    def verify(position):
        expect(free).to_be_visible()
        # Include any scheduled rendering and browser scroll anchoring in the assertion.
        actual = free.evaluate("""body => new Promise(resolve => requestAnimationFrame(() =>
            requestAnimationFrame(() => resolve([body.scrollLeft, body.scrollTop]))))""")
        assert actual == position, (actual, position)
        assert snapshot() == before

    def scroll(position):
        free.evaluate("(body, p) => body.scrollTo(...p)", position)
        verify(position)

    def revisit(view, position):
        page.click("#diagram")
        expect(page.locator("#dashboard")).to_be_hidden()
        assert snapshot() == before
        page.click(view)
        verify(position)

    def tabs(position):
        page.click("#dashTabs")
        expect(page.locator("#dashboard .dash-body.tabbed")).to_be_visible()
        page.click('#dashboard [role="tab"][data-page="outputs"]')
        page.click("#dashFree")
        verify(position)

    # Both history stacks contain entries. Navigation must neither add an edit nor clear redo.
    page.evaluate("""doc => {
        load(doc, "計測");
        change(() => {node("入力").label = "温度 / Temperature"});
        change(() => {node("入力").op.constant = 99});
    }""", project)
    page.click("#undo")
    assert page.evaluate("[undo.length, redo.length]") == [1, 1]
    before = snapshot()
    full = [383, 247]
    paired = [2391, 981]
    page.click("#front")
    verify([0, 0])
    scroll(full)
    revisit("#front", full)
    tabs(full)
    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    verify(full)

    # The first paired view inherits the full view. Subsequent visits are independent.
    page.click("#split")
    verify(full)
    scroll(paired)
    revisit("#split", paired)
    tabs(paired)
    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "ja")
    verify(paired)
    page.click("#front")
    verify(full)
    page.click("#split")
    verify(paired)
    revisit("#front", full)
    revisit("#split", paired)

    # Replace the visible document in place. IDs, filename and coordinates are identical.
    page.evaluate("doc => load(doc, '計測')", project)
    before = snapshot()
    verify([0, 0])
    scroll(paired)
    page.click("#front")
    # This time the full panel is new and wider. Clamp only this view to its own limits.
    limit = free.evaluate("b => [b.scrollWidth - b.clientWidth, b.scrollHeight - b.clientHeight]")
    assert 0 < limit[0] < paired[0], limit
    inherited = [min(previous, maximum) for previous, maximum in zip(paired, limit)]
    verify(inherited)
    page.click("#split")
    verify(paired)
    page.click("#diagram")
    page.evaluate("doc => load(doc, '計測')", project)
    before = snapshot()
    page.click("#front")
    verify([0, 0])
    page.click("#split")
    verify([0, 0])
    assert not errors, errors
    browser.close()
    print("OK: ja/en panel scroll, diagram and tab round-trips, split independence, clamping and document isolation")
