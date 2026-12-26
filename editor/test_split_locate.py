"""Keep both views open while locating stable terminal IDs in either direction."""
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
        {"id": "value", "op": {"constant": 4}, "label": "測定 / Measure"},
        {"id": "text", "op": {"constant": "停止"}, "label": "測定 / Measure"},
        {"id": "array", "op": {"constant": [1, 2]}},
        {"id": "out", "op": "display", "inputs": ["value"]},
    ]},
    "subgraphs": [{"id": "読取", "version": 2, "output": "value",
                   "graph": {"nodes": [{"id": "value", "op": {"constant": 72}}]}}],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    split = page.locator("main.splitView")
    panel = page.locator("#dashboard")
    inputs = panel.locator('[role="tab"][data-page="inputs"]')
    outputs = panel.locator('[role="tab"][data-page="outputs"]')
    control = panel.locator('[data-input="value"]')
    field = control.locator('input[type="number"]')
    text = panel.locator('[data-input="text"] textarea')
    array = panel.locator('[data-input="array"] textarea')
    indicator = panel.locator('[data-output="out"]')
    to_panel = page.locator('#menu [data-action="locate-panel"]')
    to_value = control.locator(".panelLocate")
    to_output = indicator.locator(".panelLocate")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def menu(key):
        page.click("#fit")
        card(key).locator(".nodeTitle").click(button="right")
        expect(page.locator("#menu")).to_be_visible()

    def paired():
        expect(split).to_be_visible()
        expect(panel).to_be_visible()
        expect(page.locator("#canvas")).to_be_visible()
        expect(page.locator("#split")).to_have_attribute("aria-pressed", "true")

    def terminal(key):
        paired()
        expect(card(key)).to_be_focused()
        expect(card(key)).to_be_in_viewport()
        assert page.evaluate("[scope, [...selected]]") == [0, [key]]

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '測定 / Measure')", fixture)
        before = snapshot()
        page.click("#split")
        page.click("#dashTabs")
        expect(inputs).to_have_attribute("aria-selected", "true")
        menu("out")
        labels.add((to_panel.inner_text(), to_value.inner_text()))
        to_panel.click()
        paired()
        expect(outputs).to_have_attribute("aria-selected", "true")
        expect(indicator).to_be_focused()
        to_output.press("Enter")
        terminal("out")

        menu("value")
        to_panel.click()
        paired()
        expect(inputs).to_have_attribute("aria-selected", "true")
        expect(field).to_be_focused()
        # A click while converting Japanese text cannot apply or navigate.
        text.dispatch_event("compositionstart")
        draft = "測定開始 🧪"
        text.fill(draft)
        to_value.evaluate("b => b.click()")
        paired()
        expect(text).to_be_focused()
        assert snapshot() == before
        text.dispatch_event("compositionend", {"data": draft})
        field.fill("8")
        array.fill('[1,"bad"]')
        outputs.click()
        to_output.click()
        paired()
        expect(inputs).to_have_attribute("aria-selected", "true")
        expect(array).to_be_focused()
        expect(array).to_have_attribute("aria-invalid", "true")
        expect(text).to_have_value(draft)
        expect(field).to_have_value("8")
        assert snapshot() == before
        assert page.evaluate("[...selected]") == ["value"]

        array.fill("[1,2]")
        to_value.click()
        terminal("value")
        assert page.evaluate("[node('value').op.constant, node('text').op.constant, undo.length]") == [8, draft, 1]
        expect(card("value").locator(".value")).to_have_text("8")
        page.click("#undo")
        paired()
        expect(field).to_have_value("4")
        expect(text).to_have_value("停止")
        assert page.evaluate("project") == fixture

        # A same-ID node in another scope never acquires Main's menu action.
        page.select_option("#where", index=1)
        menu("value")
        expect(to_panel).to_have_count(0)
        page.keyboard.press("Escape")
        before = snapshot()
        expect(card("value").locator(".value")).to_have_text("72")
        to_value.click()
        terminal("value")
        expect(card("value").locator(".value")).to_have_text("4")
        assert snapshot() == before

        # Standalone navigation continues to switch the active view.
        page.click("#front")
        to_value.click()
        expect(panel).to_be_hidden()
        expect(split).to_have_count(0)
        expect(card("value")).to_be_focused()
        menu("out")
        to_panel.click()
        expect(split).to_have_count(0)
        expect(indicator).to_be_focused()
        page.click("#diagram")
        assert snapshot() == before

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en split terminal navigation, tabs, IME, atomic drafts, undo, same-ID scopes and standalone views")
