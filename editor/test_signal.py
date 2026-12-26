"""Offline UI-013 and scenario 8 with the bundled Rust worker."""
import json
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

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    before = page.evaluate("[str(project), undo.length, dirty]")
    page.evaluate("""() => {
        window.analyses = 0;
        const send = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(data, ...args) {
            if (data.conversion?.signalAnalysis) window.analyses++;
            return send.call(this, data, ...args);
        };
    }""")
    page.click("#signalOpen")
    run = page.locator("#signalRun")
    output = page.locator("#signalOutput")
    rows = page.locator("#signalResults tr")
    error = page.locator("#signalError")

    def plot():
        run.click()
        expect(output).to_be_visible(timeout=20000)

    def column(index):
        return rows.locator(f"td:nth-child({index})").all_text_contents()

    assert "波形" in run.inner_text()
    page.evaluate("""() => {
        const input = $('signalSamples');
        input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
        $('signalRun').click();
        input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true }));
    }""")
    assert page.evaluate("window.analyses") == 0
    plot()
    assert column(2) == ["0", "0.25", "0.5", "0.75"]
    assert column(3) == ["10", "10.25", "10.5", "10.75"]
    assert float(page.inner_text("#signalMaxError").split()[-1]) <= 1e-12
    assert abs(float(column(5)[1].split(",")[1]) + 2) <= 1e-12
    for pair, expected in zip(column(6), (0, 1, 0, -1)):
        assert abs(complex(*map(float, pair.split(","))) - expected) <= 1e-12
    page.fill("#signalDt", "0")
    expect(output).to_be_hidden()
    run.click()
    expect(error).not_to_be_empty()
    expect(rows).to_have_count(0)
    assert page.evaluate("window.analyses") == 1

    page.fill("#signalDt", "0.5")
    page.fill("#signalSamples", "[1,null,3]")
    plot()
    assert column(3) == ["10", "10.5", "11"]
    assert column(4) == ["1", "—", "3"] and column(5) == ["—"] * 3
    assert "NON_FINITE" in error.inner_text()
    page.select_option("#signalAxis", "absolute")
    labels = page.locator("#signalPlot text").all_text_contents()
    assert "10" in labels and "11" in labels
    assert page.locator(".signal-lines").evaluate("p=>p.getTotalLength()") == 0
    assert page.locator(".signal-dots").get_attribute("d").count("M") == 2
    page.fill("#signalSamples", "[]")
    plot()
    assert "FFT_EMPTY" in error.inner_text()
    expect(rows).to_have_count(0)
    expect(page.locator("#signalPlot path")).to_have_count(1)
    expect(page.locator(".signal-axes")).to_be_visible()

    page.fill("#signalSeconds", "1700000000")
    page.fill("#signalNanos", "999999999")
    page.fill("#signalDt", "0.000000001")
    page.fill("#signalSamples", "[1,2]")
    plot()
    assert column(3) == ["1700000000.999999999", "1700000001"]
    page.click("#signalClose")
    page.wait_for_selector("#signalDialog", state="detached")
    page.click("#lang")
    page.click("#signalOpen")
    assert "FFT round trip" in run.inner_text()
    page.fill("#signalSamples", json.dumps([1] * 128))
    plot()
    expect(rows).to_have_count(50)
    page.click("#signalNext")
    assert column(1)[0] == "50"
    page.click("#signalNext")
    expect(rows).to_have_count(28)
    page.click("#signalPrevious")
    assert column(1)[0] == "50"
    assert page.locator("#signalPlot path").count() == 3
    page.fill("#signalSamples", json.dumps([1] * 4097))
    run.click()
    assert "4096" in error.inner_text()
    expect(rows).to_have_count(0)
    page.evaluate("""() => {
        const request = requestDocument;
        window.aborted = false;
        requestDocument = async (...args) => {
            args[2].addEventListener('abort', () => { window.aborted = true; });
            try { return await request(...args); }
            finally { requestDocument = request; }
        };
        $('signalSamples').value = '[0,1,0,-1]';
        $('signalRun').click();
        $('signalSamples').dispatchEvent(new Event('input', { bubbles:true }));
    }""")
    assert page.evaluate("window.aborted")
    expect(output).to_be_hidden()
    expect(error).to_be_empty()
    page.click("#signalClose")
    assert page.evaluate("[str(project), undo.length, dirty]") == before
    assert not errors, errors
    browser.close()
print("OK: bilingual waveform, exact timestamps, gaps, FFT, paging and cancellation")
