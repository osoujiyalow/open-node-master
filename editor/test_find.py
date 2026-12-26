"""ARR-012 and STR-005 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


expected = {
    "array_index": {"index": "2"},
    "text_index": {"index": "3"},
    "missing": {"index": None},
}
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

    page.select_option("#example", label="find")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="find_array"]')
        title = page.locator('[data-id="find_array"] .pin:not(.out)').nth(1).get_attribute("title")
        assert ("格納値の完全一致・許容差なし" if language == "ja" else "tolerance") in title, title
        help_text = page.inner_text("#panel")
        assert ("格納値の完全一致・許容差なし" if language == "ja" else "tolerance") in help_text, help_text
        page.evaluate("""() => change(() => { node("start").op.constant.value = "0"; })""")
        assert run() == dict(expected, array_index={"index":"0"})
        assert page.evaluate("brief(result.outputs.array_index)") == ("位置 0" if language == "ja" else "Index 0")
        assert page.evaluate("brief(result.outputs.missing)") == ("未検出" if language == "ja" else "Not found")
        page.click("#front")
        labels = page.locator("#dashboard output").all_text_contents()
        assert ("位置 0" if language == "ja" else "Index 0") in labels, labels
        assert ("未検出" if language == "ja" else "Not found") in labels, labels
        page.click("#diagram")
        page.click("#undo")
        page.evaluate("""() => change(() => { node("needle").op.constant = ""; })""")
        assert run() is None
        assert "EMPTY_NEEDLE" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    page.click('[data-id="find_array"]')
    page.click('[data-id="find_text"]', modifiers=["Shift"])
    page.click('[data-id="find_array"]', button="right")
    page.click('#menu [data-action="extract"]')
    assert page.evaluate("project.subgraphs.length") == 1
    assert run() == expected
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    page.select_option("#example", label="bilingual")
    page.set_input_files("#file", {"name": "検索.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '検索'")
    assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: literal Unicode scalar search, exact numeric search, index zero, no match and undo")
