"""IDE-007. Repair multiple independent missing calls atomically."""
import json
import shutil

from playwright.sync_api import sync_playwright, expect

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
project = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 3}},
        {"id": "missing", "op": {"call": {"id": "m4", "version": 1}}, "inputs": ["seed"]},
        {"id": "other", "op": {"call": {"id": "m5", "version": 1}}, "inputs": ["seed"]},
        {"id": "sum", "op": "add", "inputs": ["other", "missing"]},
        {"id": "out", "op": "display", "inputs": ["sum"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {"seed": {"x": 15, "y": 40}}}},
}


def library(name, offset, input_type="number"):
    return {
        "schema_version": 2, "graph": {"nodes": []}, "layout": {},
        "subgraphs": [
            {"id": "未使用" + name, "version": 1, "output": "n",
             "graph": {"nodes": [{"id": "n", "op": {"constant": 99}}]}},
            {"id": name, "version": 1, "output": "answer",
             "graph": {"nodes": [
                 {"id": "arg", "op": {"param": {"index": 0, "ty": input_type}}},
                 {"id": "delta", "op": {"constant": offset}},
                 {"id": "answer", "op": "add",
                  "inputs": ["arg" if input_type == "number" else "delta", "delta"]},
             ]}},
        ],
    }


m4, m5 = library("m4", 2), library("m5", 4)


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
        window.runRequests = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(message, ...rest) {
            if (message?.run) window.runRequests++;
            return post.call(this, message, ...rest);
        };
    }""")
    dialog = page.locator("#dependencyDialog")
    repair = dialog.locator(".repairOpen")
    apply = page.locator("#repairApply")
    error = page.locator("#repairError")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def upload(*docs):
        page.set_input_files("#repairFile", [
            {"name": f"候補-{i}.onm", "mimeType": "application/json",
             "buffer": json.dumps(doc, ensure_ascii=False).encode()}
            for i, doc in enumerate(docs)
        ])

    def untouched():
        assert snapshot() == before
        assert page.evaluate("!job && !result && window.runRequests === 0")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => { load(doc, '修復 / Repair'); window.runRequests = 0; }", project)
        before = snapshot()
        page.click("#dependencies")
        dialog.wait_for()
        assert repair.count() == 2
        target = dialog.locator("li").filter(has_text="m4 @1").locator(".repairOpen")
        labels.add(target.inner_text())
        target.click()
        assert page.locator("#repairFile").evaluate("el => el.multiple")
        expect(apply).to_be_disabled()

        for invalid in [(m4,), (m4, m5, library("m4", 9)), (m4, library("m5", 4, "bool"))]:
            count = len(workers)
            upload(*invalid)
            page.wait_for_function("!!document.getElementById('repairError')?.textContent.trim()")
            assert error.is_visible() and apply.is_disabled() and len(workers) > count
            untouched()

        count = len(workers)
        upload(m5, m4)  # The selected target need not be first.
        expect(apply).to_be_enabled(timeout=15000)
        assert len(workers) > count and not error.text_content().strip()
        untouched()
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[undo.length, redo.length, dirty, window.runRequests]") == [1, 0, True, 0]
        fixed = page.evaluate("project")
        assert fixed["graph"] == project["graph"]
        assert fixed["layout"]["onm3"]["main"] == project["layout"]["onm3"]["main"]
        assert sorted((d["id"], d["version"]) for d in fixed["subgraphs"]) == [("m4", 1), ("m5", 1)]
        page.click("#dependencies")
        dialog.wait_for()
        assert not repair.count() and not dialog.locator('[data-index="-1"]').count()
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        page.click("#undo")
        assert page.evaluate("project") == project
        page.click("#redo")
        assert page.evaluate("project") == fixed
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 12}, page.inner_text("#report")
        assert page.evaluate("window.runRequests") == 1

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en multi-file repair, missing/conflicting/incompatible candidates, atomic undo, explicit run")
