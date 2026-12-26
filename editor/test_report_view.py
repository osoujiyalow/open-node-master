"""PERF-009: inspect external profiles and test verdicts without executing the graph."""
import json
from pathlib import Path
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
example = root / "examples/report.json"


def profile(run, metric, unit, samples):
    return {"run_id": run, "metric": metric, "unit": unit, "samples": samples}


def outcome(run, name, passed):
    return {"run_id": run, "name": name, "passed": passed}


def report(profiles=(), tests=()):
    return json.dumps({"profiles": profiles, "tests": tests}, ensure_ascii=False).encode()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.starts = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(msg, ...args) {
            if (msg?.run || msg?.debug) ++window.starts;
            return post.call(this, msg, ...args);
        };
    }""")
    button = page.locator("#reportOpen")
    dialog = page.locator("#reportDialog")
    chooser = dialog.locator("#reportFile")
    pick = dialog.locator("#reportRun")
    status = dialog.locator("#reportStatus")
    verdict = dialog.locator("#reportVerdict")
    measurements = dialog.locator("#reportMeasurements tr")
    tests = dialog.locator("#reportTests tr")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, scope, dirty, result, [...selected]])")

    def unchanged():
        assert snapshot() == before
        assert page.evaluate("!job && !dbg.worker && !window.starts && !window.injected")

    def upload(payload, state="ready"):
        chooser.set_input_files({"name": "結果.json", "mimeType": "application/json",
                                 "buffer": payload})
        expect(status).to_have_attribute("data-state", state)
        if state != "ready":
            expect(measurements).to_have_count(0)
            expect(tests).to_have_count(0)
            expect(pick.locator("option")).to_have_count(0)
        unchanged()

    def runs():
        return pick.locator("option").evaluate_all("options => options.map(o => o.value)")

    def select(run, expected):
        pick.select_option(value=run)
        expect(verdict).to_have_attribute("data-state", expected)
        unchanged()

    def cells(row):
        return row.locator("td").all_inner_texts()

    labels, untested, failures = set(), set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="early_exit")
        page.evaluate("""() => {
            change(() => { node("seed").label = "測定"; });
            change(() => { node("seed").label = "再試験"; });
        }""")
        page.click("#undo")
        assert page.evaluate("[undo.length, redo.length]") == [1, 1]
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        button.evaluate("b => b.click()")
        expect(dialog).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")
        button.click()
        expect(dialog).to_be_visible()
        expect(status).to_have_attribute("data-state", "idle")
        labels.add(dialog.locator("#reportClose").inner_text())

        chooser.set_input_files(example)
        expect(status).to_have_attribute("data-state", "ready")
        assert runs() == ["試験A", "試験B"]
        select("試験A", "pass")
        expect(measurements).to_have_count(1)
        assert cells(measurements.first) == ["duration", "ms", "2", "1", "3"]
        expect(tests.first).to_have_attribute("data-state", "pass")
        assert cells(tests.first)[0] == "基準値との比較"
        select("試験B", "fail")
        assert cells(measurements.first) == ["duration", "ms", "0", "1", "—"]
        expect(tests.first).to_have_attribute("data-state", "fail")
        failures.add(cells(tests.first)[1])

        name = '<img src=x onerror="window.injected=1">'
        upload(report([
            profile("A", "time", "ms", [10, None]),
            profile("A", "time", "s", [0]),
            profile("A", "time", "ms", [1, 1, None]),
            profile("A", "voltage", "V", []),
        ], [outcome("B", "z", True), outcome("B", name, False)]))
        assert runs() == ["A", "B"]
        select("A", "untested")
        untested.add(verdict.inner_text())
        expect(tests).to_have_count(0)
        assert [cells(row) for row in measurements.all()] == [
            ["time", "ms", "3", "2", "4"],
            ["time", "s", "1", "0", "0"],
            ["voltage", "V", "0", "0", "—"],
        ]
        select("B", "fail")
        expect(measurements).to_have_count(0)
        assert cells(tests.first)[0] == name and not dialog.locator("img").count()
        expect(tests.last).to_have_attribute("data-state", "pass")

        upload(report([profile("run", f"m{i:03}", "ms", [i]) for i in range(101)],
                      [outcome("run", f"t{i:03}", i != 100) for i in range(101)]))
        expect(measurements).to_have_count(100)
        expect(tests).to_have_count(100)
        expect(verdict).to_have_attribute("data-state", "fail")
        dialog.locator("#reportMeasurementsNext").click()
        expect(measurements).to_have_count(1)
        assert cells(measurements.first)[0] == "m100"
        expect(tests).to_have_count(100)
        dialog.locator("#reportTestsNext").click()
        expect(tests).to_have_count(1)
        assert cells(tests.first)[0] == "t100"
        expect(tests.first).to_have_attribute("data-state", "fail")
        for section in ("Measurements", "Tests"):
            expect(dialog.locator(f"#report{section}Next")).to_be_disabled()
            dialog.locator(f"#report{section}Prev").click()
        expect(measurements).to_have_count(100)
        expect(tests).to_have_count(100)
        upload(report(), "empty")

        test = outcome("a", "check", False)
        for bad in (b"{", b'{"profiles":[],"profiles":[],"tests":[]}',
                    report(tests=[test, test]), report([profile("a", "V", "V", ["3"])]),
                    b" " * 1048577):
            upload(example.read_bytes())
            upload(bad, "error")
        dialog.locator("#reportClose").click()
        expect(dialog).not_to_be_visible()
        unchanged()
        page.click("#redo")
        assert page.evaluate("node('seed').label") == "再試験"

    assert len(labels) == len(untested) == len(failures) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en profile report, missing/zero, verdict, pagination, malformed files, no run")
