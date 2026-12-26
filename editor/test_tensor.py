"""Scenario 5. Run the correction example through the offline worker."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML
expected = {"at_low": True, "at_high": False, "corrected": {"dtype": "i16", "value": "254"}}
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

    page.select_option("#example", label="tensor")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        assert page.evaluate("typeOf(current(), 'reshape')") == {"tensor": {"dtype":"u8", "rank":2}}
        page.evaluate("go(1)")
        page.click('[data-id="read"]')
        page.fill("#ndIndices", '["2","0"]')
        page.click("#panel .primary")
        page.evaluate("go(0)")
        assert run() is None
        error = page.inner_text("#report.error")
        assert "INDEX" in error and "axis=0" in error, error
        page.click("#undo")
        page.evaluate("go(0)")
        assert run() == expected
        page.evaluate("connect(node('adjust'), 1, '')")
        assert run() is None
        error = page.inner_text("#report.error")
        assert "ARITY" in error and "補正" in error, error
        page.click("#undo")
        assert run() == expected
        page.click('[data-id="reshape"]')
        page.fill("#reshapeShape", '["2","3"]')
        page.click("#panel .primary")
        assert run() is None
        assert "SHAPE" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: tensor subgraph, bounds, shape, disconnected correction and undo in both languages")
