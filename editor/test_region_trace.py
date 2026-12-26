"""CTL-013. Inspect a phased region CSV without modifying or running a project."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

# Phase 2 ms, period 10 ms. Finish 0 is exactly on deadline. Finish 1
# coincides with a later tick, so the next strictly future target is 42 ms.
trace = """index,target_ns,start_ns,finish_ns,deadline_ns,overrun_ns,skipped
0,2000000,2100000,12000000,12000000,0,0
1,12000000,12300000,32000000,22000000,10000000,2
2,42000000,42100000,52400000,52000000,400000,1
3,62000000,62200000,64000000,72000000,0,0
"""
bad_traces = [
    trace.replace("10000000,2", "10000000,1"),
    trace.replace("400000,1", "399999,1"),
    trace.replace("64000000,72000000", "64000000,72001000"),
    trace.replace("3,62000000,62200000,64000000,72000000", "3,62001000,62200000,64000000,72001000"),
]

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.runRequests = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(message, ...rest) {
            if (message?.run) window.runRequests++;
            return post.call(this, message, ...rest);
        };
    }""")

    dialog = page.locator("#traceDialog")
    button = page.locator("#traceOpen")
    chooser = dialog.locator("#traceFile")
    rows = dialog.locator("#traceRows tr")
    error = dialog.locator("#traceError")
    metrics = {"traceJitter": "19800000", "traceSkipped": "3", "traceOverrun": "10000000"}

    def upload(data):
        chooser.set_input_files({"name": "計測 実測.csv", "mimeType": "text/csv", "buffer": data.encode()})

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty, result])")

    def unchanged():
        assert snapshot() == before
        assert page.evaluate("!job && window.runRequests === 0")

    labels, diagnostics = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        before = snapshot()
        labels.add(button.inner_text())
        button.click()
        dialog.wait_for()
        for i, invalid in enumerate(bad_traces):
            upload(trace)
            expect(rows).to_have_count(4)
            # Start intervals are 10.2, 29.8 and 20.1 ms. The jitter
            # calculation uses the nominal period, including skipped ticks.
            for key, value in metrics.items():
                expect(dialog.locator("#" + key)).to_have_text(value)
            assert not error.text_content().strip()
            unchanged()

            upload(invalid)
            expect(error).not_to_have_text("")
            assert error.is_visible()
            if i == 0:
                diagnostics.add(error.inner_text())
            expect(rows).to_have_count(0)
            for key, value in metrics.items():
                expect(dialog.locator("#" + key)).not_to_have_text(value)
            unchanged()
        # Keep nanosecond differences beyond Number.MAX_SAFE_INTEGER.
        large = 2**53 + 1
        skipped = (large - 1000) // 1000 + 1
        target = 1000 + skipped * 1000
        upload(trace.splitlines()[0] + "\n" +
               f"0,0,0,{large},1000,{large-1000},{skipped}\n" +
               f"1,{target},{target+1},{target+1},{target+1000},0,0\n")
        expect(rows).to_have_count(2)
        expect(rows.first).to_contain_text(str(large))
        expect(dialog.locator("#traceJitter")).to_have_text(str(target+1-1000))
        upload(trace.splitlines()[0] + "\n" + trace.splitlines()[1] + "\n")
        expect(rows).to_have_count(1)
        expect(dialog.locator("#traceJitter")).to_have_text("未計測" if lang == "ja" else "Not measured")
        unchanged()
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        unchanged()

    assert len(labels) == len(diagnostics) == 2, (labels, diagnostics)
    assert not errors, errors
    browser.close()
    print("OK: ja/en phase grid, skipped ticks, deadlines, overrun, jitter, stale rows cleared, no edits or run")
