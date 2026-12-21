"""Use a local timing trace and verify the offline viewer with exact nanoseconds."""
import shutil
from pathlib import Path
from playwright.sync_api import sync_playwright

html = Path(__file__).resolve().parents[1] / "tools/timing-view.html"
source = """id,iteration,start_ns,finish_ns,deadline_ns,interval_ns,jitter_ns,overrun_ns,skipped
測定,0,0,10,20,,,0,0
測定,1,19,50,39,19,-1,11,1
測定,2,60,70,80,41,21,0,0
B,0,9007199254740993,9007199254740994,9007199254740995,,,0,0
"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1280, "height": 900})
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def load(text):
        page.set_input_files("#file", {"name": "計測.csv", "mimeType": "text/csv",
                                       "buffer": text.encode()})

    load(source)
    page.wait_for_selector("#report")
    assert "0.000021" in page.inner_text("#summary")
    assert "−0.000001" in page.inner_text("#point")
    page.press("#chart", "ArrowRight")
    assert "0.000021" in page.inner_text("#point")
    page.select_option("#metric", "work")
    assert "0.000010" in page.inner_text("#point")
    page.select_option("#lane", "B")
    assert "9007199254.740993" in page.inner_text("#rows")
    page.click("#lang")
    assert "By iteration" in page.inner_text("#compare")
    page.set_viewport_size({"width": 375, "height": 780})
    assert page.evaluate("document.body.scrollWidth <= innerWidth")
    load("bad,csv")
    page.wait_for_selector("#report", state="hidden")
    assert "8 MiB" in page.inner_text("#message")
    assert not errors, errors
    browser.close()
    print("OK: bilingual timing viewer, signed jitter, precision, navigation and bad CSV")
