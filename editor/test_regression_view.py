"""PERF-008: compare separate measurement data without executing or editing a graph."""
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
example = root / "examples/regression.json"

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
        const original = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(msg, ...other) {
            if (msg?.run || msg?.debug) window.starts++;
            return original.call(this, msg, ...other);
        };
    }""")
    button = page.locator("#regressionOpen")
    dialog = page.locator("#regressionDialog")
    upload = dialog.locator("#regressionFile")
    reference = dialog.locator("#regressionReference")
    measured = dialog.locator("#regressionMeasured")
    absolute = dialog.locator("#regressionAbsolute")
    relative = dialog.locator("#regressionRelative")
    compare = dialog.locator("#regressionCompare")
    status = dialog.locator("#regressionStatus")
    rows = dialog.locator("#regressionRows tr")
    prev = dialog.locator("#regressionPrev")
    nxt = dialog.locator("#regressionNext")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty, result, [...selected]])")

    def unchanged():
        assert snapshot() == before
        assert page.evaluate("!job && !dbg.worker && !window.starts")

    def check(state, count=0):
        expect(status).to_have_attribute("data-state", state)
        expect(rows).to_have_count(count)
        if state != "idle":
            assert status.inner_text().strip()
        unchanged()

    def data(a, b, abs_tol="0", rel_tol="0"):
        reference.fill(json.dumps(a))
        measured.fill(json.dumps(b))
        absolute.fill(abs_tol)
        relative.fill(rel_tol)
        check("idle")

    def row(i, reason, values):
        tr = rows.nth(i)
        expect(tr).to_have_attribute("data-reason", reason)
        cells = tr.locator("td").all_inner_texts()
        assert cells[:3] == values, cells
        assert cells[3].strip()
        return cells[3]

    def invalid_file(payload):
        upload.set_input_files({"name": "不正な入力.json", "mimeType": "application/json",
                                "buffer": payload})
        check("error")

    labels, reasons, passes = set(), set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="early_exit")
        page.evaluate("""() => {
            change(() => { node("seed").label = "計測"; });
            change(() => { node("seed").label = "別名"; });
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
        labels.add(compare.inner_text())
        check("idle")
        upload.set_input_files(example)
        check("fail", 1)
        reasons.add(row(0, "tolerance", ["1", "100", "103"]))

        data([100, -100, 0], [102, -102, -1], "1", "0.01")
        measured.dispatch_event("compositionstart")
        compare.evaluate("b => b.click()")
        check("idle")
        measured.dispatch_event("compositionend")
        compare.click()
        check("pass")
        passes.add(status.inner_text())

        data([1], [1], "-1e-400", "0")
        compare.click()
        check("error")

        data([1e300], [-1], "0", "1")
        compare.click()
        check("fail", 1)

        data([10, 7, 8], [16, 7], "0", "0.5")
        compare.click()
        check("fail", 2)
        row(0, "tolerance", ["0", "10", "16"])
        row(1, "missing_measurement", ["2", "8", "—"])
        data([], [12])
        compare.click()
        check("fail", 1)
        row(0, "missing_reference", ["0", "—", "12"])

        # All 201 mismatches stay ordered across pagination and clear on edit.
        data([0] * 201, list(range(1, 202)))
        compare.click()
        check("fail", 100)
        expect(prev).to_be_disabled()
        row(99, "tolerance", ["99", "0", "100"])
        nxt.click()
        check("fail", 100)
        row(0, "tolerance", ["100", "0", "101"])
        nxt.click()
        check("fail", 1)
        row(0, "tolerance", ["200", "0", "201"])
        expect(nxt).to_be_disabled()
        prev.click()
        row(0, "tolerance", ["100", "0", "101"])

        # A duplicate must reach the strict JSON reader, not a last-key-wins parser.
        invalid_file(b'{"reference":[1],"measured":[1],"absolute":0,"relative":0,"relative":0}')
        for payload in (b'{"reference":[1]}', b'{"reference": [', b' ' * (1048576 + 1)):
            data([], [])
            compare.click()
            check("pass")
            invalid_file(payload)
        for field, bad in [(absolute, "-1"), (relative, "-0.1"), (reference, "[null]"),
                           (measured, "[1e999]"), (measured, "[1] trailing")]:
            data([1], [1])
            field.fill(bad)
            compare.click()
            check("error")

        data([0], [0])
        compare.click()
        check("pass")
        dialog.locator("#regressionClose").click()
        expect(dialog).not_to_be_visible()
        unchanged()
        page.click("#redo")
        assert page.evaluate("node('seed').label") == "別名"

    assert len(labels) == len(reasons) == len(passes) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en regression, inclusive limits, missing samples, paging, JSON, IME and isolation")
