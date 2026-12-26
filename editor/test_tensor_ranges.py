"""ARR-005, ARR-007 and ARR-013 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def tensor(values, shape=("2","2")):
    return {"shape": list(shape), "data": {"dtype": "u8", "values": list(values)}}


expected = {
    "sliced": tensor("2356"),
    "inserted": tensor("1234", ("4",)),
    "joined": tensor("1324"),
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

    page.select_option("#example", label="tensor_ranges")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for node, field, value, rank in [
            ("slice", "#tensorSliceCounts", '["2","3"]', 2),
            ("insert", "#tensorInsertPosition", "3", 1),
            ("concat", "#tensorConcatAxis", "2", 2),
        ]:
            assert page.evaluate("id => typeOf(current(), id)", node) == {
                "tensor": {"dtype": "u8", "rank": rank}
            }
            page.click(f'[data-id="{node}"]')
            page.fill(field, value)
            page.click("#panel .primary")
            assert run() is None
            assert "INDEX" in page.inner_text("#report.error"), page.inner_text("#report")
            page.click("#undo")
            assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: tensor slicing, insertion, concatenation, bounds and undo")
