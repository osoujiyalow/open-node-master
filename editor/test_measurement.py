"""Offline scenario 7, strict UTF-8, multiple files and stale result guards."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def csv(name, data):
    return {"name": name, "mimeType": "text/csv", "buffer": data}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    before = page.evaluate("[str(project),undo.length,dirty]")
    rows = page.locator("#measurementResults tr")
    run = page.locator("#measurementRun")
    error = page.locator("#measurementError")
    table = page.locator("#measurementTable")

    def expect_failure():
        run.click()
        expect(error).not_to_be_empty(timeout=20000)
        expect(table).to_be_hidden()
        expect(rows).to_have_count(0)

    page.click("#measurementOpen")
    assert page.input_value("#measurementText") == "0,1.25\n1,2.50"
    assert "平均" in run.inner_text()
    assert page.evaluate("""() => {
        const text = $('measurementText');
        text.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
        $('measurementRun').click();
        const blocked = !$('measurementRun').disabled;
        text.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true }));
        return blocked;
    }""")
    run.click()
    expect(rows).to_have_count(1, timeout=20000)
    assert rows.locator("td").all_text_contents() == ["テキスト", "1.875", "1.88"]
    page.fill("#measurementDigits", "15")
    expect(rows).to_have_count(0)
    run.click()
    expect(rows).to_have_count(1, timeout=20000)
    assert rows.locator("td").all_text_contents()[1:] == ["1.875", "1.875000000000000"]
    page.fill("#measurementDigits", "16")
    expect_failure()
    assert page.input_value("#measurementDigits") == "15"
    page.fill("#measurementDigits", "2")
    for text in ["0,1.25\n1", ""]:
        page.fill("#measurementText", text)
        expect_failure()

    # Invalidate a request synchronously before its worker can reply.
    page.fill("#measurementText", "0,3.5")
    page.evaluate("""() => {
        const request = requestDocument;
        window.finishedRequest = false;
        requestDocument = async (...args) => {
            try { return await request(...args); }
            finally { requestDocument = request; window.finishedRequest = true; }
        };
        $('measurementRun').click();
        $('measurementText').value = '0,8';
        $('measurementText').dispatchEvent(new Event('input', {bubbles: true}));
    }""")
    page.wait_for_function("window.finishedRequest")
    expect(rows).to_have_count(0)
    expect(error).to_be_empty()
    page.click("#measurementClose")
    page.wait_for_selector("#measurementDialog", state="detached")
    page.click("#lang")
    page.click("#measurementOpen")
    assert "mean" in run.inner_text()
    page.select_option("#measurementSource", "files")
    expect_failure()
    a = csv("測定.csv", b"0,1\r\n1,3\r\n2,5\r\n")
    b = csv("second.csv", b"0,5\n1,9\n2,7")
    page.set_input_files("#measurementFiles", [a])
    run.click()
    expect(rows).to_have_count(1, timeout=20000)
    assert rows.locator("td").all_text_contents() == ["測定.csv", "3", "3.00"]
    page.set_input_files("#measurementFiles", [a, b])
    run.click()
    expect(rows).to_have_count(3, timeout=20000)
    for i, expected in enumerate(["3", "6", "6"]):
        assert rows.nth(i).locator("td").all_text_contents() == [str(i+1), expected, expected + ".00"]
    page.set_input_files("#measurementFiles", [a, csv("short.csv", b"0,1")])
    expect_failure()
    long_table = "".join(f"{i},{i}\n" for i in range(201)).encode()
    page.set_input_files("#measurementFiles", [csv("left.csv", long_table), csv("right.csv", long_table)])
    run.click()
    expect(rows).to_have_count(100, timeout=20000)
    page.click("#measurementNext")
    assert rows.first.locator("td").all_text_contents() == ["101", "100", "100.00"]
    page.click("#measurementNext")
    expect(rows).to_have_count(1)
    assert rows.first.locator("td").all_text_contents() == ["201", "200", "200.00"]
    page.click("#measurementPrevious")
    expect(rows).to_have_count(100)
    page.set_input_files("#measurementFiles", [a, csv("broken.csv", b"0,\xff")])
    expect(rows).to_have_count(0)
    expect_failure()
    assert "UTF-8" in error.inner_text()
    expect(page.locator("#measurementPages")).to_be_hidden()
    page.set_input_files("#measurementFiles", [csv("bom.csv", b"\xef\xbb\xbf1,2")])
    page.fill("#measurementColumn", "0")
    expect_failure()
    page.fill("#measurementColumn", "1")
    page.evaluate("""() => {
        const data = new DataTransfer();
        data.items.add(new File(['"'.repeat(4194304)], 'escaped.csv'));
        $('measurementFiles').files = data.files;
        $('measurementFiles').dispatchEvent(new Event('change'));
    }""")
    expect_failure()
    assert "8 MiB" in error.inner_text()
    page.set_input_files("#measurementFiles", [a, csv("empty.csv", b"")])
    expect_failure()
    page.click("#measurementClose")
    assert page.evaluate("[str(project),undo.length,dirty]") == before
    assert not errors, errors
    browser.close()
print("OK: CSV means, display precision, multiple files, invalid UTF-8 and stale results")
