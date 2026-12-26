"""UI-017. Format binary64 readings without changing the graph or the gauge."""
import math
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
project = {
    "schema_version": 2, "subgraphs": [], "layout": {},
    "graph": {"nodes": [
        {"id": "n1", "op": {"constant": 1.125}},
        {"id": "out", "op": "display", "inputs": ["n1"]},
        {"id": "minus", "op": {"constant": -1.375}},
        {"id": "negative", "op": "display", "inputs": ["minus"]},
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
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    # Preserve even the sign bit of negative zero through the test transport.
    values = [0.0, -0.0, 0.5, -0.5, 1.5, 2.5, -2.5, 1.125, -1.125, 1.375, -1.375,
              math.nextafter(1.125, 0), math.nextafter(1.125, 2), 2.675, -2.675, 0.1,
              math.pi, 1e21, sys.float_info.max, sys.float_info.min, -5e-324]
    rendered = page.evaluate("""values => values.map(s => Array.from({length:16},
        (_,digits) => displayDigits(Number(s), digits)))""", [repr(n) for n in values])
    for value, readings in zip(values, rendered):
        for digits, reading in enumerate(readings):
            expected = format(value, f".{digits}f")
            assert reading == expected, (value, digits, reading, expected)

    card = page.locator('.dash-card[data-output="out"]')
    other = page.locator('.dash-card[data-output="negative"]')
    select = card.locator("select.displayDigits")
    raw = card.locator("output")
    actual = card.locator(".gaugeActual")
    needle = card.locator(".gaugeNeedle")
    status = card.locator(".gaugeStatus")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def run():
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 1.125, "negative": -1.375, "indicator": True}
        assert not page.locator('.dash-card[data-output="indicator"] .displayDigits').count()
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '表示桁 / Digits')", project)
        page.click("#front")
        before = snapshot()
        run()
        assert select.input_value() == "auto" and raw.text_content() == "1.125"
        assert select.locator("option").evaluate_all("opts => opts.map(o => o.value)") == (
            ["auto"] + [str(n) for n in range(16)])
        labels.add(select.locator("option:checked").text_content())
        select.select_option("2")
        assert raw.text_content() == "1.12"
        select.select_option("4")
        assert raw.text_content() == "1.1250"
        assert other.locator(".displayDigits").input_value() == "auto"
        other.locator(".displayDigits").select_option("2")
        assert other.locator("output").text_content() == "-1.38"
        assert raw.text_content() == "1.1250"
        for invalid in ("-1", "16", "1.5"):
            select.evaluate("""(s, invalid) => {
                const option = new Option(invalid, invalid);
                s.add(option);
                s.value = invalid;
                s.dispatchEvent(new Event("change", {bubbles:true}));
                option.remove();
            }""", invalid)
            assert select.input_value() == "4" and raw.text_content() == "1.1250"

        card.locator(".gaugeOpen").click()
        assert actual.text_content() == "1.1250"
        select.select_option("0")
        assert actual.text_content() == "1"
        assert float(needle.get_attribute("data-value")) == 1.125
        assert status.get_attribute("data-status") == "ok"
        # Both the limit and rounded display say 1.12. The actual value exceeds it.
        card.locator(".gaugeMax").fill("1.12")
        select.select_option("2")
        assert actual.text_content() == "1.12"
        assert status.get_attribute("data-status") == "high"
        assert float(needle.get_attribute("data-value")) == 1.12
        assert page.evaluate("result.outputs.out") == 1.125 and snapshot() == before
        run()
        assert select.input_value() == "2" and actual.text_content() == "1.12"
        assert status.get_attribute("data-status") == "high"
        assert other.locator("output").text_content() == "-1.38"
        card.locator(".gaugeOpen").click()
        assert raw.text_content() == "1.12"
        select.select_option("15")
        assert raw.text_content() == "1.125000000000000"
        assert snapshot() == before
        page.click("#diagram")
        page.evaluate("doc => load(doc, '別の計測')", project)
        page.click("#front")
        run()
        assert select.input_value() == "auto" and raw.text_content() == "1.125"
        assert other.locator(".displayDigits").input_value() == "auto"
        page.click("#diagram")

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en digits, binary64 ties, signed zero, invalid settings, gauges and document isolation")
