"""STR-006, STR-008 and STR-009 through the offline editor."""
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
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="text_edit")
    expected = {"trimmed": "Straße 測定 測定", "replaced": "Straße ABC測 ABC測",
                "count": {"dtype": "u64", "value": "2"},
                "uppercase": "STRASSE ABC測 ABC測", "lowercase": "straße abc測 abc測"}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="count_port"]')
        assert page.input_value("#textPortId") == "count"
        page.click('[data-id="trim"]')
        page.select_option("#textTrimEdge", value="start")
        page.click("#panel .primary")
        assert run() == {k: v if k == "count" else v + " " for k, v in expected.items()}
        page.click("#undo")
        page.click('[data-id="upper"]')
        page.select_option("#textCaseDirection", value="lower")
        page.click("#panel .primary")
        assert run() == dict(expected, uppercase=expected["lowercase"])
        page.click("#undo")
        page.evaluate("""() => change(() => { node("needle").op.constant = ""; })""")
        assert run() is None
        assert "EMPTY_NEEDLE" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
        # Keep the decomposed kana and match only the precomposed literal.
        for name, value in [("source", "か\u3099が"), ("needle", "が")]:
            page.click(f'[data-id="{name}"]')
            page.fill("#constantValue", value)
            page.click("#panel .primary")
        result = run()
        assert result["replaced"] == "か\u3099ABC測", result
        assert result["count"] == {"dtype": "u64", "value": "1"}
        page.click("#undo")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: Unicode trim, replacement count, case expansion and undo in both languages")
