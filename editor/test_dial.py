"""UI-008. Dial rotation, wraparound, limits and front-panel draft handling."""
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

    for previous, angle, current, sensitivity, low, high, expected in [
        (359, 1, 5, 1, 0, 10, 7),
        (1, 359, 5, 1, 0, 10, 3),
        (355, 10, 9, 1, 0, 10, 10),
        (10, 355, 1, 1, 0, 10, 0),
        (270, 0, 5, 0.5, -100, 100, 50),
        (0, 270, 5, 0.5, -100, 100, -40),
        (0, 90, 5, 1, -100, 100, 95),
        (220, 220, 5, 1, 0, 10, 5),
    ]:
        args = [previous, angle, current, sensitivity, low, high]
        assert page.evaluate("args => dialValue(...args)", args) == expected, args

    row = page.locator('.dash-field[data-input="n1"]')
    opening = row.locator(".dialOpen")
    number = row.locator('input[type="number"]')
    dialog = page.locator("#dialDialog")
    knob = page.locator("#dialKnob")
    error = page.locator("#dialError")
    apply = page.locator("#dialApply")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def configure(low, high, sensitivity):
        for selector, value in [("#dialMin", low), ("#dialMax", high), ("#dialSensitivity", sensitivity)]:
            page.fill(selector, str(value))

    def reading():
        assert not error.text_content().strip()
        assert number.input_value() == "5" and snapshot() == before
        return float(page.locator("#dialOutput").evaluate("e => e.value ?? e.textContent"))

    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, 'ダイヤル / Dial')", project)
        page.click("#front")
        before = snapshot()
        opening.click()
        dialog.wait_for()
        configure(-200, 200, 1)
        assert reading() == 5
        knob.scroll_into_view_if_needed()
        box = knob.bounding_box()
        cx = box["x"] + box["width"] / 2
        cy = box["y"] + box["height"] / 2
        radius = 81 if lang == "ja" else min(box["width"], box["height"]) * 0.4
        page.mouse.move(cx, cy - radius)
        page.mouse.down()
        page.mouse.move(cx + radius, cy, steps=8)
        page.mouse.up()
        # Pointer coordinates may be rounded to device pixels.
        assert abs(reading() - 95) < 2, reading()
        adjusted = reading()
        page.locator("#dialMax").press("Control+a")
        page.locator("#dialMax").press_sequentially("150")
        assert reading() == adjusted
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert number.input_value() == "5" and snapshot() == before

        opening.click()
        for low, high, sensitivity in [(0, 10, 0), (10, 0, 1)]:
            configure(low, high, sensitivity)
            if apply.is_enabled():
                apply.click()
            assert dialog.is_visible() and error.text_content().strip()
            assert number.input_value() == "5" and snapshot() == before
        messages.add(error.text_content())
        configure(0, 10, 1)
        assert reading() == 5
        for key, expected in [("ArrowRight", 6), ("ArrowLeft", 5), ("ArrowUp", 6),
                              ("ArrowDown", 5), ("ArrowRight", 6), ("ArrowRight", 7)]:
            knob.press(key)
            assert reading() == expected, key
        apply.click()
        dialog.wait_for(state="hidden")
        assert number.input_value() == "7" and snapshot() == before
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 7}, page.inner_text("#dashError")
        assert page.evaluate("[node('n1').op.constant, undo.length, dirty]") == [7, 1, True]
        page.click("#diagram")
        page.click("#undo")
        assert page.evaluate("node('n1').op.constant") == 5
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 5}

    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en dial, shortest arc, pointer, keyboard, limits, cancel, draft, run and undo")
