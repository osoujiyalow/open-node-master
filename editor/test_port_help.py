"""SUB-011. Show localized port help literally, without executing or editing the call."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
markup = '<strong title="説明">値 & Sample</strong> **raw**'
project = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 8}},
        {"id": "invoke", "op": {"call": {"id": "計測", "version": 2}}, "inputs": ["seed"]},
        {"id": "out", "op": "display", "inputs": ["invoke"]},
    ]},
    "subgraphs": [
        {"id": "計測", "version": 1, "output": "legacy",
         "graph": {"nodes": [{"id": "legacy", "op": {"constant": True}}]}},
        {"id": "計測", "version": 2, "output": "ratio", "exports": ["positive"],
         "graph": {"nodes": [
             {"id": "gain", "op": {"param": {"index": 1, "ty": "number", "default": 1.5}}},
             {"id": "sample", "label": markup, "op": {"param": {"index": 0, "ty": "number"}}},
             {"id": "zero", "op": {"constant": 0}},
             {"id": "positive", "label": "正値", "op": "greater", "inputs": ["sample", "zero"]},
             # Evaluating the main output would fail, inspecting its type must succeed.
             {"id": "ratio", "label": "係数", "op": "divide", "inputs": ["gain", "zero"]},
         ]}},
    ],
    "layout": {},
}
empty = {"schema_version": 2, "graph": {"nodes": []}, "subgraphs": [], "layout": {}}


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
    dialog = page.locator("#portHelpDialog")
    text = dialog.locator("pre#portHelpText")
    button = page.locator("#portHelpOpen")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def untouched():
        assert snapshot() == before
        assert page.evaluate("!job && !result && window.runRequests === 0")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '計測 / Measure')", project)
        page.locator('#nodes [data-id="invoke"]').click()
        before = snapshot()
        labels.add(button.inner_text())
        button.click()
        dialog.wait_for()
        assert dialog.evaluate("el => el.matches(':modal')")
        expect(text).to_contain_text("gain", timeout=15000)
        content = text.text_content()
        assert markup in content and not text.locator("strong").count(), content
        assert "legacy" not in content and "zero" not in content, content
        lines = content.splitlines()
        version, direction, required, optional, default, missing, output = (
            ("版2", "入力", "必須", "任意", "既定値", "未記入", "出力") if lang == "ja" else
            ("Version 2", "Input", "Required", "Optional", "Default", "Not provided", "Output")
        )
        assert "計測" in lines[0] and version in lines[0], content
        expected = [
            (direction, "sample", "f64", required, markup),
            (direction, "gain", "f64", optional, default, "1.5", missing),
            (output, "ratio", "f64", "係数"),
            (output, "positive", "bool", "正値"),
        ]
        assert len(lines) == len(expected) + 1, content
        for line, words in zip(lines[1:], expected):
            assert all(word in line for word in words), (line, words)
        untouched()
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        untouched()

        page.select_option("#callTarget", index=0)
        button.click()
        expect(text).to_contain_text("legacy")
        assert "gain" not in text.text_content()
        untouched()
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        button.click()
        dialog.wait_for()
        page.evaluate("doc => load(doc, '新規 / New')", empty)
        dialog.wait_for(state="detached")
        assert page.evaluate("project") == empty
        assert page.evaluate("!job && !result && !dirty && !undo.length && !redo.length && !window.runRequests")

    page.evaluate("""doc => {
        doc.subgraphs[1].graph.nodes.find(n => n.id === 'sample').label = 'x'.repeat(4200000);
        load(doc, 'Long label');
    }""", project)
    page.locator('#nodes [data-id="invoke"]').click()
    button.click()
    page.wait_for_function("document.getElementById('portHelpText')?.textContent.length > 4200000")
    assert not page.locator("#portHelpError").text_content()
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en typed call help, defaults, literal labels, exports, Escape and load, no run or edits")
