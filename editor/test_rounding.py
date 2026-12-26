"""NUM-018 to NUM-020 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="rounding")
    expected = dict(rounded_x=2, rounded_y=4, rounded_z=-2, ceiling=-1, floored=-2)
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.evaluate("""() => change(() => {
            node("x").op.constant = -0.5;
            node("fraction").op.constant = 1.2;
        })""")
        assert run() == dict(expected, rounded_x=0, ceiling=2, floored=1)
        assert page.evaluate("Object.is(result.outputs.rounded_x, -0)")
        page.click("#undo")
        page.evaluate("""() => change(() => {
            node("fraction").op.constant = {dtype: "i8", value: "1"};
        })""")
        assert run() is None
        assert page.locator("#report.error").count()
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: ties to even, signed zero, directed rounding and type checks in both languages")
