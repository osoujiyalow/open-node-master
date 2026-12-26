"""LOG-007 to LOG-009 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


expected = {"inside": True, "limited": 5, "chosen": 7}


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

    page.select_option("#example", label="bounds")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="range"]')
        assert page.is_checked("#includeLower") and page.is_checked("#includeUpper")
        page.uncheck("#includeUpper")
        page.click("#panel .primary")
        assert run() == {"inside": False, "limited": 5, "chosen": 9}
        page.click("#undo")
        assert run() == expected
        page.evaluate("""() => change(() => { node("lo").op.constant = 10; })""")
        assert run() is None
        assert "INVALID_BOUNDS" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: range endpoint inclusion, clamp, eager selection, inverted bounds and undo")
