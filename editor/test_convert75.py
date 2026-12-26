"""Round-trip every example through the offline converter, without executing code."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML
expected = {
    "arithmetic": "multiply", "for": "for_loop", "while": "while_loop",
    "case": "case", "bool": "case", "caseText": "case",
    "array": "constant", "size": "size", "sum": "sum", "text": "constant",
    "concat": "concat", "length": "length", "bytes": "byte_length", "multi": "call",
}
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1180, "height": 760})
    page.set_default_timeout(20000)
    errors, requests, dialogs = [], [], []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("request", lambda req: requests.append(req.url))

    def confirm(dialog):
        dialogs.append(dialog.type)
        if dialog.type == "confirm":
            dialog.accept()
        else:
            dialog.dismiss()

    page.on("dialog", confirm)
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.conversions = [];
        window.runs = 0;
        const send = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(data, ...args) {
            if (data.run || data.debug) window.runs++;
            if (data.conversion) window.conversions.push(data.conversion.action);
            return send.call(this, data, ...args);
        };
    }""")

    def convert(action, language, example):
        page.click("#convert" + action)
        page.wait_for_function("!document.getElementById('convertImport').disabled")
        error = page.inner_text("#convertError")
        assert not error, (language, example, action, error)
        assert page.inner_text("#convertManifest").strip(), (language, example, action)
        assert page.evaluate("!job && result === null && !dbg.worker && window.runs === 0")
        assert page.evaluate("window.conversions.at(-1)") == action.lower()

    seen = 0
    previous_labels = []
    for language in ("python", "rust"):
        if language == "rust":
            page.click("#lang")
        page.click("#convertOpen")
        page.select_option("#convertLanguage", language)
        selector = page.locator("#convertSample")
        choices = selector.evaluate("s => Array.from(s.options, o => o.value)")
        labels = selector.locator("option").all_text_contents()
        assert expected.keys() <= set(choices) and len(choices) == len(set(choices))
        assert labels != previous_labels and len(labels) == len(set(labels))
        previous_labels = labels
        if not seen:
            assert selector.input_value() == "arithmetic"
        samples = set()
        for key in choices:
            selector.select_option(key)
            page.click("#convertExample")
            source = page.input_value("#convertSource")
            assert source.strip() and source not in samples, (language, key)
            samples.add(source)
            assert not page.input_value("#convertOutput")
            assert page.is_disabled("#convertDownload")
            convert("Import", language, key)
            assert page.evaluate("dirty && project.schema_version === 2 && project.graph.nodes.length > 0")
            operations = page.evaluate("[project, ...defs()].flatMap(g => g.graph.nodes.map(op))")
            assert "display" in operations and expected.get(key, "display") in operations, (language, key, operations)
            if key == "multi":
                assert page.evaluate("defs().length >= 2")
            snapshot = page.evaluate("str(project)")
            convert("Export", language, key)
            assert page.evaluate("str(project)") == snapshot
            assert page.input_value("#convertOutput").strip(), (language, key)
            assert page.is_enabled("#convertDownload")
            seen += 1
        page.click("#convertClose")
    assert dialogs == ["confirm"] * (seen - 1), dialogs
    assert page.evaluate("window.conversions") == ["import", "export"] * seen
    assert not [r for r in requests if r.startswith(("http:", "https:"))]
    assert not errors, errors
    browser.close()
    print(f"OK: {seen} bilingual examples imported and exported without execution")
