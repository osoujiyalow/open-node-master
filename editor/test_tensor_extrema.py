"""ARR-019 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def scalar(dtype, value):
    return {"dtype": dtype, "value": str(value)}


expected = {
    "max": scalar("u8", 5),
    "max_index": scalar("u64", 0),
    "min": scalar("u8", 1),
    "min_index": scalar("u64", 1),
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

    page.select_option("#example", label="tensor_extrema")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for name in ("max_index", "min", "min_index"):
            node = name + "_port"
            assert page.evaluate("id => typeOf(current(), id)", node) == {
                "scalar": expected[name]["dtype"]
            }
            page.click(f'[data-id="{node}"]')
            assert page.input_value("#tensorPortId") == name
        page.select_option("#tensorPortId", value="max_index")
        page.click("#panel .primary")
        assert run() == dict(expected, min_index=scalar("u64", 0))
        page.click("#undo")
        assert run() == expected
        page.evaluate("""() => change(() => {
            node("source").op.constant.values = [];
            node("array").op.reshape.shape = ["0"];
        })""")
        assert run() is None
        assert "EMPTY_EXTREMA" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: extrema, first ties, exact index types, port selection, empty input and undo")
