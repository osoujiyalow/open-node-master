"""UI-016. Composite row-major straight RGBA8 without changing the raw output."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
opaque = [255, 0, 0, 255, 0, 0, 255, 255]
pixels = opaque + [255, 0, 0, 0, 255, 0, 0, 128]
white = opaque + [255, 255, 255, 255, 255, 127, 127, 255]
black = opaque + [0, 0, 0, 255, 128, 0, 0, 255]


def vector(values):
    return {"dtype": "u8", "values": list(map(str, values))}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def compose(values, width, height, background):
        return page.evaluate("""([v,w,h,bg]) => {
            Object.freeze(v.values);
            const result = rgbaPixels(Object.freeze(v), w, h, bg);
            if (!(result instanceof Uint8ClampedArray)) throw Error('Wrong buffer type');
            return Array.from(result);
        }""", [vector(values), width, height, background])

    assert compose(opaque, 2, 1, "#ffffff") == opaque
    assert compose(pixels, 2, 2, "#ffffff") == white
    assert compose(pixels, 2, 2, "#000000") == black
    # Check all alpha levels and all three channels against integer arithmetic.
    ramp, reference = [], []
    for alpha in range(256):
        foreground, background = [253, 101, 8], [18, 52, 86]
        ramp.extend([*foreground, alpha])
        reference.extend((f * alpha + b * (255 - alpha) + 127) // 255
                         for f, b in zip(foreground, background))
        reference.append(255)
    assert compose(ramp, 256, 1, "#123456") == reference
    for width, height, data in [(2, 1, opaque[:7]), (1, 1, opaque), (0, 1, []),
                                (1, 0, []), (1.5, 1, opaque[:6]), (2**32 - 1, 2**32 - 1, [])]:
        assert page.evaluate("""([value,w,h]) => {
            try { rgbaPixels(value, w, h, '#ffffff'); return false; }
            catch (error) { return !!error.message; }
        }""", [vector(data), width, height]), (width, height)

    opening = page.locator('.dash-card[data-output="pixels"] .imageOpen')
    dialog = page.locator("#imageDialog")
    background = dialog.locator("#imageBackground")
    canvas = dialog.locator("#imageCanvas")
    error = dialog.locator("#imageError")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def configure(width, height, color):
        page.fill("#imageWidth", str(width))
        page.fill("#imageHeight", str(height))
        background.evaluate("""(input,color) => {
            input.value = color;
            input.dispatchEvent(new Event('input', {bubbles:true}));
            input.dispatchEvent(new Event('change', {bubbles:true}));
        }""", color)
        page.click("#imageApply")
        assert snapshot() == before

    def check(width, height, expected):
        assert canvas.is_visible()
        result = canvas.evaluate("""c => [c.width,c.height,
            Array.from(c.getContext('2d').getImageData(0,0,c.width,c.height).data)]""")
        assert result == [width, height, expected], result
        bounds = canvas.bounding_box()
        assert abs(bounds["width"] / bounds["height"] - width / height) < 0.1, bounds

    messages = set()
    page.select_option("#example", label="rgba")
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.click("#front")
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.pixels") in (vector(pixels), {"bytes": pixels})
        before = snapshot()
        opening.click()
        dialog.wait_for()
        configure(2, 2, "#ffffff")
        assert not error.text_content().strip()
        check(2, 2, white)
        configure(2, 2, "#000000")
        assert not error.text_content().strip()
        check(2, 2, black)
        configure(3, 2, "#ffffff")
        assert error.is_visible() and error.inner_text().strip()
        messages.add(error.inner_text())
        check(2, 2, black)
        configure(4, 1, "#ffffff")
        assert not error.text_content().strip()
        check(4, 1, white)
        assert page.evaluate("""() => {
            const v = result.outputs.pixels.bytes;
            const original = v.slice();
            try {
                for (const [w,h] of [[1,32767],[250000,1],[8200,2],[8193,30],[30,8193]]) {
                    v.length = 4*w*h;
                    v.fill(255);
                    v[v.length-2] = 7;
                    imageWidth.value = w;
                    imageHeight.value = h;
                    imageApply.click();
                    const tiles = document.querySelectorAll('.imageTiles canvas');
                    const last = tiles[tiles.length-1];
                    const box = last.getBoundingClientRect();
                    if (tiles.length < 2 || box.width < 1 || box.height < 1 ||
                        last.getContext('2d').getImageData(last.width-1,last.height-1,1,1).data[2] !== 7)
                        return false;
                }
                return true;
            } finally { v.length = 0; v.push(...original); }
        }""")
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        page.click("#diagram")

    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en RGBA8, all alpha levels, row order, aspect, dimension errors and no edits")
