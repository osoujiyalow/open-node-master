"""UI-018. Unit text annotates the displayed number without scaling it."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
project = {
    "schema_version": 2, "subgraphs": [], "layout": {},
    "graph": {"nodes": [
        {"id": "n1", "op": {"constant": 5}},
        {"id": "out", "op": "display", "inputs": ["n1"]},
        {"id": "other", "op": "display", "inputs": ["n1"]},
        {"id": "flag", "op": {"constant": True}},
        {"id": "indicator", "op": "display", "inputs": ["flag"]},
    ]},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('.dash-card[data-output="out"]')
    other = page.locator('.dash-card[data-output="other"]')
    unit = card.locator("input.displayUnit")
    digits = card.locator(".displayDigits")
    raw = card.locator("output")
    actual = card.locator(".gaugeActual")
    meter = card.locator('[role="meter"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def unchanged():
        assert snapshot() == before
        assert page.evaluate("result?.outputs") == {"out": 5, "other": 5, "indicator": True}
        assert other.locator("output").text_content() == "5"
        assert other.locator(".displayUnit").input_value() == ""

    def run():
        page.click("#dashRun")
        page.wait_for_function("!job")
        unchanged()

    def check_gauge(text, suffix):
        assert actual.text_content() == text, actual.text_content()
        assert float(meter.get_attribute("aria-valuenow")) == 5
        assert float(card.locator(".gaugeNeedle").get_attribute("data-value")) == 5
        assert card.locator(".gaugeStatus").get_attribute("data-status") == "ok"
        assert suffix in meter.get_attribute("aria-valuetext")
        unchanged()

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '単位表示 / Display units')", project)
        page.click("#front")
        before = snapshot()
        run()
        assert not page.locator('.dash-card[data-output="indicator"] .displayUnit').count()
        assert unit.is_visible() and unit.input_value() == ""
        unit.focus()
        note = "数値換算なし" if lang == "ja" else "No numeric conversion"
        assert note in card.inner_text(), card.inner_text()
        for value, expected in [("mV", "5 mV"), ("V", "5 V"), ("", "5")]:
            unit.fill(value)
            assert raw.text_content() == expected
            assert note in card.inner_text()
            unchanged()

        # A composition can produce provisional input events before the commit.
        unit.fill("V")
        unit.dispatch_event("compositionstart")
        unit.evaluate("""input => {
            input.value = 'でん';
            input.dispatchEvent(new InputEvent('input', {bubbles:true, isComposing:true}));
        }""")
        assert raw.text_content() == "5 V"
        unit.evaluate("""input => {
            input.value = '電圧😀';
            input.dispatchEvent(new CompositionEvent('compositionend', {bubbles:true, data:input.value}));
        }""")
        page.wait_for_function("""() =>
            document.querySelector('.dash-card[data-output="out"] output').textContent === '5 電圧😀'""")
        unchanged()
        # A cancelled edit restores the selected text just after compositionend.
        unit.evaluate("""input => {
            const original = input.value;
            input.dispatchEvent(new CompositionEvent('compositionstart', {bubbles:true}));
            input.value = '仮';
            input.dispatchEvent(new InputEvent('input', {bubbles:true, isComposing:true}));
            input.dispatchEvent(new CompositionEvent('compositionend', {bubbles:true, data:''}));
            input.value = original;
        }""")
        assert raw.text_content() == "5 電圧😀"
        literal = '<b>µV</b>'
        unit.fill(literal)
        assert raw.text_content() == "5 " + literal and not raw.locator("b").count()
        unit.fill("mV")
        digits.select_option("2")
        assert raw.text_content() == "5.00 mV"
        card.locator(".gaugeOpen").click()
        check_gauge("5.00 mV", "mV")
        unit.fill("V")
        check_gauge("5.00 V", " V")
        assert "mV" not in meter.get_attribute("aria-valuetext")
        unit.fill("")
        assert actual.text_content() == "5.00"
        assert " V" not in meter.get_attribute("aria-valuetext")
        unit.fill("µA")
        digits.select_option("auto")
        check_gauge("5 µA", "µA")
        run()
        assert unit.input_value() == "µA"
        check_gauge("5 µA", "µA")
        page.click("#diagram")
        page.evaluate("doc => load(doc, '別の計測')", project)
        page.click("#front")
        run()
        assert unit.input_value() == "" and raw.text_content() == "5"
        page.click("#diagram")

    assert not errors, errors
    browser.close()
    print("OK: ja/en units, no conversion, simulated IME, literal text, digits, gauge and isolation")
