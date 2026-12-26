"""NUM-022 and NUM-023 through the offline editor."""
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
    page.on("dialog", lambda dialog: dialog.accept("検索") if dialog.type == "prompt" else dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="complex")
    expected = {"z": {"dtype": "f64", "real": "3", "imaginary": "-4"},
                "real": 3, "imaginary": -4}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="imaginary_port"]')
        assert page.input_value("#complexPortId") == "imaginary"
        page.evaluate("""() => change(() => {
            node("a").op.constant = {dtype: "f32", value: "-0"};
            node("b").op.constant = {dtype: "f32", value: "2.5"};
        })""")
        assert run() == {"z": {"dtype": "f32", "real": "-0", "imaginary": "2.5"},
                         "real": {"dtype": "f32", "value": "-0"},
                         "imaginary": {"dtype": "f32", "value": "2.5"}}
        page.evaluate("""() => change(() => { node("b").op.constant = -4; })""")
        assert run()["z"]["dtype"] == "f64"
        assert page.evaluate("Object.is(result.outputs.real, -0)")
        page.evaluate("""() => change(() => { node("a").op.constant = {dtype:"i8",value:"3"}; })""")
        assert run() is None
        assert page.locator("#report.error").count()
        for _ in range(3):
            page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: complex components, precision, signed zero and undo in both languages")
