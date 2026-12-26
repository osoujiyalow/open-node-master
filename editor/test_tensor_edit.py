"""ARR-001, ARR-006 and ARR-014 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def tensor(values, cols="2"):
    return {"shape": ["2", cols], "data": {"dtype": "u8", "values": list(values)}}


expected = {
    "filled": tensor("777777", "3"),
    "original": tensor("1234"),
    "replaced": tensor("1294"),
    "rows": tensor("3412"),
    "columns": tensor("2143"),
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

    page.select_option("#example", label="tensor_edit")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for node, field, value, code in [
            ("fill", "#tensorFillShape", '["1000001"]', "LIMIT"),
            ("replace", "#tensorReplaceIndices", '["1","2"]', "INDEX"),
            ("reverse_rows", "#tensorReverseAxis", "-1", "INDEX"),
        ]:
            assert page.evaluate("id => typeOf(current(), id)", node) == {
                "tensor": {"dtype": "u8", "rank": 2}
            }
            page.click(f'[data-id="{node}"]')
            page.fill(field, value)
            page.click("#panel .primary")
            assert run() is None
            assert code in page.inner_text("#report.error"), page.inner_text("#report")
            page.click("#undo")
            assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: tensor initialization, immutable replacement, axis reversal, limits and undo")
