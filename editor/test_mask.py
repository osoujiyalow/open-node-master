"""LOG-017 and ARR-020 through the offline editor."""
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

    def expected(values, indices, all_true):
        def tensor(dtype, items):
            return {"shape": [str(len(items))], "data": {"dtype": dtype, "values": list(items)}}
        return {"selected": tensor("u8", values), "indices": tensor("u64", indices),
                "all_true": all_true}

    page.select_option("#example", label="mask")
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected("77", "02", False), page.inner_text("#report")
        page.click('[data-id="indices_port"]')
        assert page.input_value("#tensorPortId") == "indices"
        for checked in (True, False):
            page.click('[data-id="mask"]')
            page.fill("#boolTensorValues", "[true,true,true]" if checked else "[false,false,false]")
            page.click("#panel .primary")
            assert run() == (expected("787", "012", True) if checked else expected("", "", False))
            page.click("#undo")
        page.click('[data-id="mask"]')
        page.fill("#boolTensorShape", '["1"]')
        page.fill("#boolTensorValues", "[true]")
        page.click("#panel .primary")
        assert run() is None
        report = page.inner_text("#report.error")
        assert all(s in report for s in ("MASK_LENGTH", "values=3", "mask=1")), report
        page.click("#undo")
        assert run() == expected("77", "02", False)
    assert not errors, errors
    browser.close()
print("OK: boolean masks, original indices, length mismatch and undo in both languages")
