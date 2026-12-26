"""SUB-005. Preview type-based dispatch, then commit a materialized cast and call."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def definition(version, ty):
    return {
        "id": "計測", "version": version, "output": "answer",
        "graph": {"nodes": [
            {"id": "arg", "op": {"param": {"index": 0, "ty": ty}}},
            {"id": "answer", "op": "add" if version != 1 else "subtract", "inputs": ["arg", "arg"]},
        ]},
    }


project = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": {"dtype": "i16", "value": "8"}}},
        {"id": "invoke", "label": "計測 / Measure",
         "op": {"call": {"id": "計測", "version": 1}}, "inputs": ["seed"]},
        {"id": "out", "op": "display", "inputs": ["invoke"]},
    ]},
    "subgraphs": [
        definition(1, {"scalar": "i16"}),
        definition(2, {"scalar": "i32"}),
        definition(3, "number"),
    ],
    "layout": {},
}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors, workers = [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("worker", lambda worker: workers.append(worker.url))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.runRequests = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(message, ...rest) {
            if (message?.run) window.runRequests++;
            return post.call(this, message, ...rest);
        };
    }""")
    dialog = page.locator("#bindDialog")
    apply = dialog.locator("#bindApply")
    preview = dialog.locator("#bindPreview")
    error = dialog.locator("#bindError")
    integer = dialog.locator('.bindCandidate[data-id="計測"][data-version="2"]')
    floating = dialog.locator('.bindCandidate[data-id="計測"][data-version="3"]')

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
        page.evaluate("doc => { load(doc, '実装 / Binding'); window.runRequests = 0; }", project)
        page.locator('#nodes [data-id="invoke"]').click()
        before = snapshot()
        page.click("#bindOpen")
        dialog.wait_for()
        labels.add(preview.inner_text())
        assert not dialog.locator(".bindCandidate:checked").count()
        expect(apply).to_be_disabled()
        integer.check()
        floating.check()
        count = len(workers)
        preview.click()
        page.wait_for_function("!!document.getElementById('bindError')?.textContent.trim()")
        assert len(workers) > count and error.is_visible()
        expect(apply).to_be_disabled()
        untouched()

        integer.uncheck()
        count = len(workers)
        preview.click()
        expect(apply).to_be_enabled(timeout=15000)
        assert len(workers) > count and not error.text_content().strip()
        target = dialog.locator(".bindTarget").inner_text()
        assert "計測" in target and "3" in target, target
        expect(dialog.locator(".bindCast")).to_have_count(1)
        untouched()
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[undo.length, redo.length, dirty, window.runRequests]") == [1, 0, True, 0]
        fixed = page.evaluate("project")
        nodes = {n["id"]: n for n in fixed["graph"]["nodes"]}
        assert len(nodes) == 4
        call = nodes["invoke"]
        assert call["op"] == {"call": {"id": "計測", "version": 3}}
        assert call["label"] == "計測 / Measure"
        cast = nodes[call["inputs"][0]]
        assert cast["inputs"] == ["seed"]
        assert cast["op"] == {"cast": {"dtype": "f64", "rounding": "exact"}}
        assert nodes["out"]["inputs"] == ["invoke"]
        page.click("#undo")
        assert page.evaluate("project") == project
        page.click("#redo")
        assert page.evaluate("project") == fixed
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 16}, page.inner_text("#report")
        assert page.evaluate("window.runRequests") == 1

        page.evaluate("doc => load(doc, 'A')", project)
        page.locator('#nodes [data-id="invoke"]').click()
        page.click("#bindOpen")
        floating.check()
        preview.click()
        expect(apply).to_be_enabled()
        page.evaluate("doc => load(doc, 'B')", project)
        dialog.wait_for(state="hidden")
        assert page.evaluate("[name, dirty, undo.length, project]") == ["B", False, 0, project]

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en ambiguous implementations, detached preview, exact f64 cast, atomic undo and manual run")
