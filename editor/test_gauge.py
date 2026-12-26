"""UI-009. Gauges bound the needle while retaining the real numeric result."""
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
        {"id": "n1", "op": {"constant": 120}},
        {"id": "out", "op": "display", "inputs": ["n1"]},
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

    for value, low, high, needle, position, status in [
        (120, 0, 100, 100, 1, "high"), (-1, 0, 100, 0, 0, "low"),
        (0, 0, 100, 0, 0, "ok"), (100, 0, 100, 100, 1, "ok"),
        (-15, -20, 0, -15, 0.25, "ok"), (0, -1e308, 1e308, 0, 0.5, "ok"),
    ]:
        view = page.evaluate("args => gaugeView(...args)", [value, low, high])
        assert view == {"value": value, "needle": needle, "position": position, "status": status}, view
    for args in [[1, 3, 3], [1, 3, 2]]:
        assert page.evaluate("""args => {
            try { gaugeView(...args); return false; }
            catch (error) { return !!error.message; }
        }""", args), args

    card = page.locator('.dash-card[data-output="out"]')
    opening = card.locator(".gaugeOpen")
    minimum = card.locator(".gaugeMin")
    maximum = card.locator(".gaugeMax")
    actual = card.locator(".gaugeActual")
    status = card.locator(".gaugeStatus")
    needle = card.locator(".gaugeNeedle")
    error = card.locator(".gaugeError")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def run(expected):
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected, "indicator": True}
        assert not page.locator('.dash-card[data-output="indicator"] .gaugeOpen').count()

    def check(value, state):
        assert float(actual.text_content()) == value
        assert status.get_attribute("data-status") == state
        assert needle.is_visible()
        low, high = float(minimum.input_value()), float(maximum.input_value())
        bounded = min(high, max(low, value))
        assert float(needle.get_attribute("data-value")) == bounded
        assert float(needle.evaluate("e => parseFloat(e.style.left)")) == (bounded - low) * 100 / (high - low)
        meter = card.locator('[role="meter"]')
        assert float(meter.get_attribute("aria-valuenow")) == bounded
        assert str(value) in meter.get_attribute("aria-valuetext")
        assert not error.text_content().strip()
        assert page.evaluate("result.outputs.out") == value
        if state != "ok":
            assert status.inner_text().strip(), state

    labels, messages = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '計測 / Measurement')", project)
        page.click("#front")
        before = snapshot()
        run(120)
        assert not minimum.is_visible()
        opening.click()
        assert minimum.input_value() == "0" and maximum.input_value() == "100"
        check(120, "high")
        labels.add(status.inner_text())
        maximum.fill("200")
        check(120, "ok")
        minimum.fill("150")
        check(120, "low")
        for invalid in ["150", "140"]:
            maximum.fill(invalid)
            assert error.is_visible() and error.inner_text().strip()
            assert snapshot() == before
        messages.add(error.inner_text())
        maximum.fill("250")
        check(120, "low")
        run(120)
        assert minimum.input_value() == "150" and maximum.input_value() == "250"
        check(120, "low")
        assert snapshot() == before

        # A changed numeric input creates one edit. Gauge options create none.
        page.fill('.dash-field[data-input="n1"] input[type="number"]', "200")
        run(200)
        check(200, "ok")
        assert minimum.input_value() == "150" and maximum.input_value() == "250"
        assert page.evaluate("[undo.length, dirty]") == [1, True]

        # An unrelated document can use the same display ID.
        page.click("#diagram")
        page.evaluate("doc => load(doc, '別の計測')", project)
        page.click("#front")
        run(120)
        assert not minimum.is_visible()
        opening.click()
        check(120, "high")
        assert minimum.input_value() == "0" and maximum.input_value() == "100"
        assert snapshot() == before
        page.click("#diagram")

    assert len(labels) == len(messages) == 2, (labels, messages)
    assert not errors, errors
    browser.close()
    print("OK: ja/en gauge, actual value, bounds, invalid settings, rerun, history and project isolation")
