"""ARR-008 and ARR-017 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def tensor(values, shape=None):
    return {"shape": shape or [str(len(values))], "data": {"dtype": "u8", "values": list(values)}}


expected = {
    "remaining": tensor("14"),
    "deleted": tensor("23"),
    "remainder": tensor("1346", ["2","2"]),
    "removed": tensor("25"),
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

    page.select_option("#example", label="tensor_split")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for node in ("deleted_port", "split_port"):
            assert page.evaluate("id => typeOf(current(), id)", node) == {
                "tensor": {"dtype": "u8", "rank": 1}
            }
            page.click(f'[data-id="{node}"]')
            assert page.input_value("#tensorPortId") == "removed"
        page.click('[data-id="split"]')
        page.select_option("#tensorSplitDirection", value="row")
        page.click("#panel .primary")
        assert run() == dict(expected, removed=tensor("456"), remainder=tensor("123", ["1","3"]))
        page.click("#undo")
        page.click('[data-id="delete"]')
        page.fill("#tensorDeleteStart", "4")
        page.fill("#tensorDeleteCount", "0")
        page.click("#panel .primary")
        assert run() == dict(expected, remaining=tensor("1234"), deleted=tensor(""))
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: remainder and removed ports, row and column split, empty deletion and undo")
