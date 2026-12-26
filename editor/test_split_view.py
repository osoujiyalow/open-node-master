"""UI-022. Exercise the paired diagram and panel against the offline engine."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
fixture = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "value", "op": {"constant": 4}},
        {"id": "text", "op": {"constant": "停止"}},
        {"id": "array", "op": {"constant": [1, 2]}},
        {"id": "result", "op": "display", "inputs": ["value"]},
    ]},
    "subgraphs": [{"id": "読取", "version": 2, "output": "value", "graph": {
        "nodes": [{"id": "value", "op": {"constant": 72}}],
    }}],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1680, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    panel = page.locator("#dashboard")
    canvas = page.locator("#canvas")
    split = page.locator("#split")
    paired = page.locator("main.splitView")
    numeric = panel.locator('[data-input="value"] input[type="number"]')
    text = panel.locator('[data-input="text"] textarea')
    array = panel.locator('[data-input="array"] textarea')
    diagram_value = page.locator('#nodes [data-id="value"] > .value')
    diagram_result = page.locator('#nodes [data-id="result"] > .value')
    output = panel.locator('[data-output="result"] output')

    def snapshot():
        return page.evaluate("str([project, name, scope, [...selected], undo, redo, dirty])")

    def side_by_side():
        expect(paired).to_be_visible()
        expect(split).to_have_attribute("aria-pressed", "true")
        expect(panel).to_be_visible()
        expect(canvas).to_be_visible()
        a, b = sorted([panel.bounding_box(), canvas.bounding_box()], key=lambda rect: rect["x"])
        assert a["width"] > 0 and a["x"] + a["width"] <= b["x"] + 1, (a, b)
        assert 0 <= a["x"] and b["x"] + b["width"] <= 1681, (a, b)

    def diagram_only():
        page.click("#diagram")
        expect(paired).to_have_count(0)
        expect(panel).to_be_hidden()
        expect(canvas).to_be_visible()
        expect(page.locator("#diagram")).to_have_attribute("aria-pressed", "true")

    def right_click_blank():
        box = canvas.bounding_box()
        page.mouse.click(box["x"] + 25, box["y"] + 28, button="right")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '計測 / Measurement')", fixture)
        before = snapshot()
        split.click()
        side_by_side()
        labels.add(split.inner_text())
        assert snapshot() == before
        right_click_blank()
        page.locator('#diagramPalette [data-palette-key="constant"]').click()
        added = page.evaluate("nodes().at(-1).id")
        assert added not in {"value", "text", "array", "result"}
        expect(page.locator(f'#nodes .node[data-id="{added}"]')).to_have_count(1)
        expect(panel.locator(f'[data-input="{added}"] input[type="number"]')).to_have_value("0")
        assert page.evaluate("undo.length") == 1
        page.click("#undo")
        side_by_side()
        expect(panel.locator(f'[data-input="{added}"]')).to_have_count(0)
        expect(page.locator(f'#nodes .node[data-id="{added}"]')).to_have_count(0)
        assert page.evaluate("project") == fixture

        page.click('#nodes [data-id="text"] > .pin.out')
        assert page.evaluate("wire === 'text'")
        numeric.fill("8")
        assert page.evaluate("!wire")
        numeric.fill("4")
        assert page.evaluate("diagramActive() && !wire")
        diagram_value.click()
        assert page.evaluate("selected.has('value')")
        # A composition must not leave the paired view or start a run.
        before = snapshot()
        draft = "測定開始 / Start 🧪"
        text.dispatch_event("compositionstart")
        text.fill(draft)
        page.evaluate("() => { $('diagram').click(); $('dashRun').click(); }")
        side_by_side()
        assert page.evaluate("!job && !result") and snapshot() == before
        text.dispatch_event("compositionend", {"data": draft})
        numeric.fill("9")
        right_click_blank()
        expect(page.locator("#menu")).to_be_hidden()
        expect(text).to_have_value(draft)
        assert snapshot() == before
        expect(diagram_value).to_have_text("4")
        page.click("#dashApply")
        expect(panel).to_be_focused()
        page.keyboard.press("Delete")
        expect(diagram_value).to_have_text("9")
        expect(numeric).to_have_value("9")
        assert page.evaluate("[node('text').op.constant, undo.length]") == [draft, 1]
        right_click_blank()
        expect(page.locator("#diagramPalette")).to_be_visible()
        page.keyboard.press("Escape")
        expect(page.locator("#menu")).to_be_hidden()

        # Invalid input cannot partially apply a second draft, hide it, or run.
        before = snapshot()
        numeric.fill("12")
        array.fill('[1,"bad"]')
        page.click("#diagram")
        side_by_side()
        expect(array).to_have_attribute("aria-invalid", "true")
        expect(array).to_be_focused()
        expect(numeric).to_have_value("12")
        assert snapshot() == before
        page.click("#dashRun")
        assert page.evaluate("!job && !result") and snapshot() == before
        expect(diagram_value).to_have_text("9")
        array.fill("[1,2]")
        page.click("#dashRun")
        page.wait_for_function("!job")
        side_by_side()
        assert page.evaluate("result?.outputs?.result") == 12, page.inner_text("#report")
        expect(diagram_value).to_have_text("12")
        expect(diagram_result).to_have_text("12")
        expect(output).to_have_text("12")
        expect(panel).to_be_focused()
        page.keyboard.press("Delete")
        expect(diagram_value).to_have_text("12")
        page.click("#undo")
        expect(diagram_value).to_have_text("9")
        expect(numeric).to_have_value("9")
        expect(output).to_have_count(0)
        diagram_only()

        # The panel represents Main even when the diagram has a same-ID child.
        page.select_option("#where", index=1)
        diagram_value.click()
        before = snapshot()
        assert page.evaluate("[scope, [...selected]]") == [1, ["value"]]
        page.click("#front")
        expect(paired).to_have_count(0)
        expect(panel).to_be_visible()
        expect(numeric).to_have_value("9")
        numeric.fill("17")
        split.click()
        expect(numeric).to_have_value("17")
        assert page.evaluate("!diagramActive()")
        numeric.fill("9")
        assert page.evaluate("diagramActive()")
        side_by_side()
        for width in (1280, 1024, 700, 500):
            page.set_viewport_size({"width": width, "height": 900})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
            a, b = canvas.bounding_box(), panel.bounding_box()
            assert (a["x"] + a["width"] <= b["x"] + 1 if width >= 700 else
                    a["y"] + a["height"] <= b["y"] + 1), (width, a, b)
        page.set_viewport_size({"width": 1680, "height": 1000})
        expect(diagram_value).to_have_text("72")
        expect(numeric).to_have_value("9")
        assert snapshot() == before
        page.click("#front")
        expect(paired).to_have_count(0)
        expect(panel).to_be_visible()
        diagram_only()
        assert snapshot() == before

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en split view, placement, drafts, IME, validation, run, undo and graph scope")
