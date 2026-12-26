"""ARR-004 through the offline editor."""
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

    def matrix(values):
        return {"shape": ["2", "2"], "data": {"dtype": "u8", "values": list(values)}}

    page.select_option("#example", label="stack")
    expected = {"stacked": matrix("1234"), "filled": matrix("1230"),
                "valid": {"shape": ["2", "2"], "values": [True, True, True, False]}}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="valid_port"]')
        assert page.input_value("#stackPortId") == "valid"
        page.click('[data-id="pad"]')
        page.fill("#constantValue", "9")
        page.click("#panel .primary")
        assert run() == dict(expected, filled=matrix("1239"))
        page.click("#undo")
        page.click('[data-id="short"] .out')
        page.click('[data-id="stack"] [data-port="item1"]')
        assert run() is None
        report = page.inner_text("#report.error")
        assert "SHAPE" in report and "input=1" in report, report
        page.click("#undo")
        assert run() == expected
        page.click('[data-id="four"] .out')
        page.click('[data-id="short"] [data-port="item1"]')
        assert run() == dict(expected, filled=matrix("1234"),
                             valid={"shape": ["2","2"], "values": [True] * 4})
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: regular and padded stacking, validity, adding a pin and shape error in both languages")
