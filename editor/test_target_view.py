"""IDE-003. Online hardware and graph execution are not needed for target planning."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
broken = {
    "schema_version": 2, "layout": {}, "subgraphs": [],
    "graph": {"nodes": [{"id": "out", "op": "display", "inputs": ["missing"]}]},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors, workers = [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("worker", lambda worker: workers.append(worker.url))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.startedRuns = 0;
        window.monitors = 0;
        const monitor = startMonitor;
        startMonitor = (...args) => { ++window.monitors; return monitor(...args); };
        const original = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(message, ...rest) {
            if (message?.run) ++window.startedRuns;
            return original.call(this, message, ...rest);
        };
    }""")
    opening = page.locator("#targetPlan")
    dialog = page.locator("#targetDialog")
    target = dialog.locator("#planTarget")
    unsupported = dialog.locator("#planUnsupported .unsupportedNode")
    nodes = dialog.locator("#planGraphs .planNode")
    error = dialog.locator("#planError")
    status = dialog.locator("#planStatus")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty, scope, result])")

    def untouched():
        assert snapshot() == before
        assert page.evaluate("!job && !result && !window.startedRuns && !window.monitors")
        assert page.is_hidden("#liveDAQ")

    def open_dialog():
        opening.click()
        dialog.wait_for()
        assert target.input_value() == "compute"
        untouched()

    def compute():
        dialog.locator('#planUnsupported .unsupportedNode[data-node="source0"]').wait_for()
        assert sorted(unsupported.evaluate_all("rows => rows.map(r => r.dataset.node)")) == [
            "source0", "source1"]
        assert not nodes.count() and not error.text_content().strip()
        assert status.text_content().strip()
        untouched()

    def close():
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        untouched()

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="synchronized")
        before = snapshot()
        count = len(workers)
        open_dialog()
        compute()
        labels.add(opening.inner_text())
        page.set_viewport_size({"width":1050, "height":840})
        for selector in ("#targetPlan", "#replaceLabels"):
            assert page.locator(selector).evaluate("b => b.scrollWidth <= b.clientWidth")
        page.set_viewport_size({"width":1440, "height":960})
        assert len(workers) > count

        target.select_option("mock")
        dialog.locator('#planGraphs .planNode[data-node="source0"]').wait_for()
        assert not unsupported.count() and not error.text_content().strip()
        assert sorted(nodes.evaluate_all("rows => rows.map(r => r.dataset.node)")) == [
            "count", "samples", "source0", "source1", "wave0", "wave1"]
        untouched()
        target.select_option("compute")
        compute()

        # Delay a real, completed worker response until a newer selection has
        # rendered. This exercises stale-result protection independently of abort.
        page.evaluate("""() => {
            const request = requestDocument;
            window.releasePlan = null;
            requestDocument = async (...args) => {
                requestDocument = request;
                const value = await request(...args);
                await new Promise(resolve => { window.releasePlan = resolve; });
                return value;
            };
        }""")
        target.select_option("mock")
        page.wait_for_function("typeof window.releasePlan === 'function'")
        target.select_option("compute")
        compute()
        page.evaluate("""async () => {
            window.releasePlan();
            await new Promise(resolve => requestAnimationFrame(() => resolve()));
        }""")
        assert target.input_value() == "compute" and not nodes.count()
        compute()
        close()

        open_dialog()
        page.evaluate("doc => load(doc, '未配線 / Broken')", broken)
        dialog.wait_for(state="hidden")
        before = snapshot()
        open_dialog()
        page.wait_for_function("!!document.getElementById('planError')?.textContent.trim()")
        assert error.is_visible() and not nodes.count() and not unsupported.count()
        close()

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en compute and mock planning, stale switch, invalid graph and no acquisition or edits")
