"""TYP-010 through the offline editor."""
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

    page.select_option("#example", label="path")
    expected = {
        "relative": {"text": "../data", "style": "posix", "absolute": False},
        "absolute": {"text": "/data", "style": "posix", "absolute": True},
        "windows": {"text": r"C:\計測\..\data", "style": "windows", "absolute": True},
    }
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="win"]')
        assert page.input_value("#pathStyle") == "windows"
        page.select_option("#pathStyle", "posix")
        page.click("#panel .primary")
        assert run()["windows"] == dict(expected["windows"], style="posix", absolute=False)
        page.click("#undo")
        page.evaluate('() => change(() => { node("rel_text").op.constant = ""; })')
        assert run() is None
        assert "PATH_INVALID" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
        assert page.evaluate("""() => brief({text:"𠮷".repeat(300),style:"posix",absolute:false})
            .endsWith("𠮷".repeat(256) + "…")""")
    assert not errors, errors
    browser.close()
print("OK: path style, UTF-8, parent components, invalid input and undo")
