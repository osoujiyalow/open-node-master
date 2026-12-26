"""UI-007. A slider proposes a number in the front panel before the graph changes."""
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
        {"id": "n1", "op": {"constant": 4}},
        {"id": "out", "op": "display", "inputs": ["n1"]},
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

    for position, low, high, step, expected in [
        (0.5, 0, 10, 2, 6), (1.2, 0, 10, 2, 10), (-0.1, 0, 10, 2, 0),
        (0.4999, 0, 10, 2, 4), (0.5, -10, 0, 2, -4),
        (0.15, 0, 1, 0.1, 0.2), (0.35, 0, 1, 0.1, 0.4),
        (0.5, -0.3, 0, 0.1, -0.1),
    ]:
        actual = page.evaluate("args => sliderValue(...args)", [position, low, high, step])
        assert actual == expected, (position, low, high, step, actual)
    assert page.evaluate("sliderPosition(4, 0, 10)") == 0.4
    assert page.evaluate("sliderPosition(-5, -10, 0)") == 0.5
    for args in [[0.5, 0, 10, 0], [0.5, 0, 10, -1], [0.5, 10, 0, 1]]:
        assert page.evaluate("""args => {
            try { sliderValue(...args); return false; }
            catch (error) { return !!error.message; }
        }""", args), args

    row = page.locator('.dash-field[data-input="n1"]')
    opening = row.locator(".sliderOpen")
    number = row.locator('input[type="number"]')
    dialog = page.locator("#sliderDialog")
    error = page.locator("#sliderError")
    apply = page.locator("#sliderApply")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def configure(low, high, step):
        for selector, value in [("#sliderMin", low), ("#sliderMax", high), ("#sliderStep", step)]:
            page.fill(selector, str(value))

    def slide(position, expected):
        page.locator("#sliderRange").evaluate("""(range, position) => {
            range.value = String(position);
            range.dispatchEvent(new Event("input", {bubbles:true}));
        }""", position)
        text = page.locator("#sliderOutput").evaluate("e => e.value ?? e.textContent")
        assert float(text) == expected, text
        assert not error.text_content().strip()
        assert snapshot() == before

    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, 'スライダー / Slider')", project)
        page.click("#front")
        before = snapshot()
        opening.click()
        dialog.wait_for()
        configure(0, 1000000, 1)
        assert page.locator("#sliderOutput").text_content() == "4"
        page.press("#sliderRange", "ArrowRight")
        assert page.locator("#sliderOutput").text_content() == "5"
        configure(0, 1, 0.1)
        slide(1500, 0.2)
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert number.input_value() == "4" and snapshot() == before

        opening.click()
        for low, high, step in [(0, 10, 0), (0, 10, -1), (10, 0, 2)]:
            configure(low, high, step)
            if apply.is_enabled():
                apply.click()
            assert dialog.is_visible() and error.text_content().strip()
            assert number.input_value() == "4" and snapshot() == before
        messages.add(error.text_content())
        configure(0, 10, 2)
        slide(0, 0)
        slide(10000, 10)
        slide(5000, 6)
        page.press("#sliderRange", "ArrowLeft")
        assert page.input_value("#sliderRange") == "4000"
        page.press("#sliderRange", "ArrowUp")
        assert page.input_value("#sliderRange") == "6000"
        apply.click()
        dialog.wait_for(state="hidden")
        assert number.input_value() == "6" and snapshot() == before
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 6}, page.inner_text("#dashError")
        assert page.evaluate("[node('n1').op.constant, undo.length, dirty]") == [6, 1, True]
        page.click("#diagram")
        page.click("#undo")
        assert page.evaluate("node('n1').op.constant") == 4
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 4}

    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en slider clamping, decimal ties, invalid settings, draft, execution and undo")
