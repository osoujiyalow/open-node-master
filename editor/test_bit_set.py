"""TYP-013 through the offline editor."""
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

    page.select_option("#example", label="bit_set")
    expected = {"out": {"width": 4, "bits": "0101"}}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="set"]')
        page.fill("#bitSetWidth", "8")
        page.click("#panel .primary")
        assert run() == {"out": {"width": 8, "bits": "00000101"}}
        page.click("#undo")
        page.evaluate("""() => change(() => { node("source").op.constant.values[1] = "4"; })""")
        assert run() is None
        assert "BIT_RANGE" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
        page.evaluate("""() => change(() => { node("set").op.bit_set.width = 65; })""")
        assert run()["out"]["bits"] == "0" * 62 + "101"
        assert "65" in page.evaluate("brief(result.outputs.out)")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: repeated bit positions, leading zeros, out-of-range input and undo")
