"""Copy last-run numeric output into either regression field without executing again."""
import json
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.executions = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(msg, ...args) {
            if (msg?.run || msg?.debug) ++window.executions;
            return post.call(this, msg, ...args);
        };
    }""")
    dialog = page.locator("#regressionDialog")
    pick = dialog.locator("#regressionOutput")
    use_ref = dialog.locator("#regressionUseReference")
    use_measured = dialog.locator("#regressionUseMeasured")
    reference = dialog.locator("#regressionReference")
    measured = dialog.locator("#regressionMeasured")
    compare = dialog.locator("#regressionCompare")
    status = dialog.locator("#regressionStatus")
    rows = dialog.locator("#regressionRows tr")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, result, window.executions])")

    def show():
        page.click("#regressionOpen")
        expect(dialog).to_be_visible()

    def close():
        dialog.locator("#regressionClose").click()
        expect(dialog).not_to_be_visible()

    def unavailable():
        show()
        for control in (pick, use_ref, use_measured):
            expect(control).not_to_be_visible()
        close()

    def options():
        return pick.locator("option").evaluate_all("opts => opts.map(o => o.value)")

    def check(state, count):
        expect(status).to_have_attribute("data-state", state)
        expect(rows).to_have_count(count)

    captions = set()
    for runs, lang in enumerate(("ja", "en"), 1):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="early_exit")
        before = snapshot()
        unavailable()
        assert snapshot() == before
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"completed": 3, "final": 5, "history": [3, 4, 5]}
        assert page.evaluate("window.executions") == runs
        before = snapshot()
        show()
        captions.add((use_ref.inner_text(), use_measured.inner_text()))
        assert set(options()) == {"completed", "final", "history"}
        pick.select_option("history")
        expect(dialog.locator(".regressionOutputTools code")).to_have_text("history")
        use_ref.click()
        assert json.loads(reference.input_value()) == [3, 4, 5]
        expect(measured).to_have_value("")
        pick.select_option("final")
        use_measured.click()
        assert json.loads(measured.input_value()) == [5]
        pick.select_option("history")
        expect(dialog.locator(".regressionOutputTools code")).to_have_text("history")
        compare.click()
        check("fail", 3)
        expect(rows.nth(1)).to_have_attribute("data-reason", "missing_measurement")
        page.dispatch_event("#search", "compositionstart")
        use_measured.click()
        page.dispatch_event("#search", "compositionend")
        assert json.loads(measured.input_value()) == [5]
        check("fail", 3)
        use_measured.click()
        check("idle", 0)
        assert json.loads(measured.input_value()) == [3, 4, 5]
        compare.click()
        check("pass", 0)
        assert snapshot() == before

        # Even if node IDs and data are identical, reject a different run.
        pick.evaluate("p => p.value = 'final'")
        page.evaluate("result = structuredClone(result)")
        use_ref.click()
        use_measured.click()
        check("pass", 0)
        for field in (reference, measured):
            assert json.loads(field.input_value()) == [3, 4, 5]
        close()
        assert snapshot() == before
        page.evaluate("change(() => {node('count').op.constant = 0;})")
        assert page.evaluate("!result")
        unavailable()
        assert page.evaluate("window.executions") == runs

        # Exercise values that cannot be produced by a successful finite f64 graph.
        page.evaluate("""() => { result = {outputs:{
            text:"3", flag:true, missing:null, nan:NaN, inf:Infinity,
            mixed:[1,false], nested:[[1]], broken:[0,NaN], sparse:new Array(3),
            typed:{dtype:"i16",values:["1"]}, tooLong:Array(50001).fill(1)
        }}; }""")
        unavailable()
        page.evaluate("""() => Object.assign(result.outputs, {
            empty:[], signed:-0, samples:[0.5,-2.75], large:Array(50000).fill(Number.MAX_VALUE)
        }) && true""")
        show()
        assert options() == ["empty", "signed", "samples", "large"]
        use_ref.click()
        assert json.loads(reference.input_value()) == []
        pick.select_option("signed")
        use_measured.click()
        assert measured.evaluate("f => Object.is(JSON.parse(f.value)[0], -0)")
        pick.select_option("large")
        use_ref.click()
        expect(dialog.locator("#regressionOutputNotice")).to_contain_text("1 MiB")
        assert json.loads(reference.input_value()) == []
        pick.select_option("samples")
        page.evaluate("result.outputs.samples[1] = Infinity")
        use_ref.click()
        assert json.loads(reference.input_value()) == []
        close()
        page.evaluate("result = null")
        assert page.evaluate("window.executions") == runs

    assert len(captions) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en last-run output, scalar/array, IME, stale and invalid sources, no reruns")
