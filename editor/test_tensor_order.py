"""ARR-011, ARR-015 and ARR-016 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def tensor(values):
    return {"shape": [str(len(values))], "data": {"dtype": "u8", "values": list(values)}}


expected = {
    "sorted": tensor("1123"),
    "descending": tensor("3211"),
    "rotated": tensor("1312"),
    "distinct": tensor("312"),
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

    page.select_option("#example", label="tensor_order")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for node in ("sort", "unique", "rotate"):
            assert page.evaluate("id => typeOf(current(), id)", node) == {
                "tensor": {"dtype": "u8", "rank": 1}
            }
        page.click('[data-id="sort"]')
        page.select_option("#tensorSortOrder", value="descending")
        page.click("#panel .primary")
        assert run() == dict(expected, sorted=tensor("3211"))
        page.click("#undo")
        page.click('[data-id="rotate"]')
        page.fill("#tensorRotateShift", "-1")
        page.click("#panel .primary")
        assert run() == dict(expected, rotated=tensor("1213"))
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: stable ordering, rotation, unique values and bilingual undo")
