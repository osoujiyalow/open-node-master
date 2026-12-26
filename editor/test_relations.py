"""LOG-001 to LOG-006 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def compare(a, b):
    return {"same": a == b, "different": a != b, "below": a < b,
            "at_most": a <= b, "above": a > b, "at_least": a >= b}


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

    page.select_option("#example", label="relations")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == compare(7, 7), page.inner_text("#report")
        for term in ("eq", "ne", "lt", "le", "gt", "ge"):
            assert page.evaluate("id => typeOf(current(), id)", term) == "bool"
        page.evaluate("""() => change(() => { node("left").op.constant.value = "-1"; })""")
        assert run() == compare(-1, 7)
        page.evaluate("""() => change(() => { node("left").op.constant.value = "8"; })""")
        assert run() == compare(8, 7)
        page.evaluate("""() => change(() => {
            node("left").op.constant.dtype = "i64";
            node("right").op.constant.dtype = "u64";
        })""")
        assert run() is None
        assert page.locator("#report.error").count()
        for _ in range(3):
            page.click("#undo")
        assert run() == compare(7, 7)
    assert not errors, errors
    browser.close()
print("OK: six mixed numeric comparisons, incompatible ranges, bilingual undo")
