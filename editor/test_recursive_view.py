"""SUB-009. Run isolated recursion from the tree without evaluating or editing main."""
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
project = json.loads((root / "examples/factorial.onm").read_text(encoding="utf-8"))


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors, workers = [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("worker", lambda worker: workers.append(worker.url))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.mainRequests = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(message, ...rest) {
            if (message?.run) window.mainRequests++;
            return post.call(this, message, ...rest);
        };
    }""")
    dialog = page.locator("#recursiveDialog")
    run = dialog.locator("#recRun")
    args = dialog.locator("#recArgs")
    limit = dialog.locator("#recLimit")
    result = dialog.locator("#recResult")
    error = dialog.locator("#recError")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def untouched():
        assert snapshot() == before
        assert page.evaluate("!job && !result && window.mainRequests === 0")

    def succeeds(expected):
        count = len(workers)
        run.click()
        expect(result).to_have_text(expected, timeout=15000)
        assert len(workers) > count and not error.text_content().strip()
        untouched()

    def fails():
        run.click()
        page.wait_for_function("!!document.getElementById('recError')?.textContent.trim()")
        assert error.is_visible() and not result.text_content().strip()
        untouched()
        return error.inner_text()

    labels, diagnostics = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '階乗 / Factorial')", project)
        before = snapshot()
        page.click("#recursiveOpen")
        dialog.wait_for()
        labels.add(run.inner_text())
        dialog.locator("#recSample").click()
        for role, name in [("Guard", "atZero"), ("Base", "unit"),
                           ("Descend", "decrement"), ("Combine", "product")]:
            choice = dialog.locator("#rec" + role)
            assert json.loads(choice.input_value()) == {"id": name, "version": 1}
        assert json.loads(args.input_value()) == [3]
        assert limit.input_value() == "4"
        untouched()
        succeeds("6.0")
        limit.fill("3")
        assert not result.text_content().strip()
        depth_error = fails()
        diagnostics.add(depth_error)
        limit.fill("4.0000000000000001")
        assert fails() != depth_error

        # A fresh valid result must replace the diagnostic. Wrong input types
        # then have to discard that result just like the depth failure did.
        args.fill("[0]")
        limit.fill("1")
        succeeds("1.0")
        args.fill('["3"]')
        limit.fill("4")
        assert not result.text_content().strip()
        assert fails() != depth_error
        args.fill("[3]")
        succeeds("6.0")
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        untouched()

    assert len(labels) == 2 and len(diagnostics) == 2, (labels, diagnostics)
    assert not errors, errors
    browser.close()
    print("OK: ja/en factorial, depth limit and argument errors, fresh results, no main run or edits")
