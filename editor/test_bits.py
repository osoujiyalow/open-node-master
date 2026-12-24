"""LOG-014 to LOG-016 through the offline editor."""
from pathlib import Path
import shutil

from playwright.sync_api import sync_playwright


html = Path(__file__).resolve().parents[1] / "target/ONM-Phase11EF.html"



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

    def byte(n):
        return {"dtype": "u8", "value": str(n)}

    page.select_option("#example", label="bits")
    expected = {"shifted": byte(2), "rotated": byte(192), "extracted": byte(5)}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for name, direction, changed in [
            ("shift", "right", dict(expected, shifted=byte(64))),
            ("rotate", "left", dict(expected, rotated=byte(3))),
        ]:
            page.click(f'[data-id="{name}"]')
            page.select_option("#bitDirection", value=direction)
            page.click("#panel .primary")
            assert run() == changed
            page.click("#undo")
            assert run() == expected
        for name in ("k", "p"):
            page.evaluate("""name => change(() => { node(name).op.constant.value = "8"; })""", name)
            assert run() is None
            assert "BIT_RANGE" in page.inner_text("#report.error")
            page.click("#undo")
            assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: bit directions, range errors and undo in both languages")
