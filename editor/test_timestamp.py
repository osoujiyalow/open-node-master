"""TYP-011 through the offline editor."""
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

    page.select_option("#example", label="timestamp")
    expected = {"instant": {"seconds": "0", "nanos": 500000000},
                "seconds": {"dtype": "i64", "value": "2082844800"},
                "nanos": {"dtype": "u32", "value": "500000000"}}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="nanos_port"]')
        assert page.input_value("#timestampPortId") == "nanos"
        page.click('[data-id="split"]')
        assert page.input_value("#timestampEpoch") == "legacy1904"
        page.select_option("#timestampEpoch", "unix1970")
        page.click("#panel .primary")
        assert run() == dict(expected, seconds={"dtype": "i64", "value": "0"})
        page.click("#undo")
        page.evaluate('() => change(() => { node("ns").op.constant.value = "1000000000"; })')
        assert run() is None
        assert "WAVE_CONFIG" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: explicit UTC epochs, nanosecond port, boundary and undo")
