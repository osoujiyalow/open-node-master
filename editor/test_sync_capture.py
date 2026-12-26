"""Offline scenario 1 in the bilingual editor, using the bundled WASI worker."""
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
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    before = page.evaluate("[str(project), undo.length, dirty]")
    page.click("#syncCaptureOpen")

    def loc(suffix):
        return page.locator("#syncCapture" + suffix)

    def run(count):
        loc("Run").click()
        expect(loc("Output")).to_be_visible(timeout=20000)
        expect(loc("Results tr")).to_have_count(count)
        expect(loc("Error")).to_be_empty()

    def select(name):
        loc("Preset").select_option(name)
        expect(loc("Output")).to_be_hidden()
        expect(loc("Status")).to_be_empty()

    assert "模擬計測" in loc("Run").inner_text()
    page.evaluate("""() => {
        const input = $('syncCapturePlan');
        input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
        $('syncCaptureRun').click();
        $('syncCaptureClose').click();
        if (!$('syncCaptureDialog').open || $('syncCaptureRun').disabled) throw Error('IME');
        input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true }));
    }""")
    run(1)
    assert loc("Results td").all_text_contents() == [
        "1", "20 / 50 / 50", "7", "初回 / 0", "[10,90,160,255]", "[[1],[2],[1],[0]]"
    ]
    assert loc("Accepted").inner_text() == loc("Generated").inner_text() == "4"
    assert loc("Primary").inner_text() == loc("Related").inner_text() == "なし"

    for example, code in [("timeout", "TIMEOUT · output"), ("missing", "TIMEOUT · image"),
                          ("cancelled", "CANCELLED · cancel")]:
        select(example)
        run(0)
        assert "確定なし" in loc("Status").inner_text()
        assert loc("Primary").inner_text() == code
        assert loc("Stopped").inner_text() == loc("Released").inner_text() == "成功"

    broken = json.loads(loc("Plan").input_value())
    broken.update(fail_stop=True, fail_release=True)
    loc("Plan").fill(json.dumps(broken, ensure_ascii=False))
    expect(loc("Output")).to_be_hidden()
    run(0)
    assert loc("Primary").inner_text() == "CANCELLED · cancel"
    assert loc("Related").inner_text() == "IO · stop, IO · release"
    assert loc("Stopped").inner_text() == loc("Released").inner_text() == "失敗"

    loc("Close").click()
    page.wait_for_selector("#syncCaptureDialog", state="detached")
    page.click("#lang")
    page.click("#syncCaptureOpen")
    assert "Run simulation" in loc("Run").inner_text()
    select("retrigger")
    run(2)
    assert loc("Starts").inner_text() == "5, 50"
    assert loc("Ignored").inner_text() == "1 / 0"
    assert loc("Generated").inner_text() == "8"
    assert loc("Results tr:first-child td").all_text_contents()[:3] == ["1", "46 / 45 / 46", "7"]
    assert loc("Results tr:last-child td").all_text_contents()[:4] == ["2", "70 / 90 / 90", "10", "Gap / 2"]
    plan = json.loads(loc("Plan").input_value())
    plan["events"][3]["number"] = 2**64 - 1
    loc("Plan").fill(json.dumps(plan, ensure_ascii=False))
    run(2)
    assert loc("Results tr:last-child td").all_text_contents()[2:4] == [
        str(2**64 - 1), f"Gap / {2**64 - 9}"
    ]

    for invalid in [dict(plan, generation_notifications=False), dict(plan, auto_start=True)]:
        loc("Plan").fill(json.dumps(invalid))
        expect(loc("Error")).to_be_empty()
        loc("Run").click()
        expect(loc("Error")).not_to_be_empty(timeout=20000)
        expect(loc("Output")).to_be_hidden()
        expect(loc("Results tr")).to_have_count(0)
    select("paired")
    larger = json.loads(loc("Plan").input_value())
    larger.update(width=65, height=1)
    larger["events"][0]["pixels"] = list(range(65))
    loc("Plan").fill(json.dumps(larger))
    run(1)
    assert loc("Results small").inner_text() == "First 64 of 65"
    assert json.loads(loc("Results td:nth-child(5) div").inner_text()) == list(range(64))
    loc("Plan").fill("あ" * 180000)
    loc("Run").click()
    expect(loc("Error")).to_contain_text("512 KiB")
    expect(loc("Output")).to_be_hidden()
    page.evaluate("""() => {
        const request = requestDocument;
        window.aborted = false;
        requestDocument = async (...args) => {
            args[2].addEventListener('abort', () => { window.aborted = true; });
            try { return await request(...args); }
            finally { requestDocument = request; }
        };
        $('syncCapturePlan').value = syncPlans.paired;
        $('syncCaptureRun').click();
        $('syncCapturePlan').dispatchEvent(new Event('input', { bubbles: true }));
    }""")
    assert page.evaluate("window.aborted")
    expect(loc("Output")).to_be_hidden()
    expect(loc("Error")).to_be_empty()
    loc("Close").click()
    assert page.evaluate("[str(project), undo.length, dirty]") == before
    assert not errors, errors
    browser.close()
print("OK: offline synchronized capture, generation pairing, u64 frames, cleanup, IME and cancellation")
