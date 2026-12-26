"""ARR-002, ARR-009 and ARR-010. Run the matrix example through the offline worker."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML
def tensor(values):
    return {"shape": ["3", "2"], "data": {"dtype": "u8", "values": list(values)}}


expected = {
    "count": {"dtype":"u64","value":"6"},
    "shape": {"dtype":"u64","values":["2","3"]},
    "transposed": tensor("142536"),
    "reshaped": tensor("123456"),
}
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

    page.select_option("#example", label="matrix")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        assert page.evaluate("typeOf(current(), 'swap')") == {"tensor": {"dtype":"u8", "rank":2}}
        page.click('[data-id="reshape"]')
        page.fill("#reshapeShape", '["2","2"]')
        page.click("#panel .primary")
        assert run() is None
        assert "SHAPE" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: size, transpose, reshape, mismatch and undo in both languages")
