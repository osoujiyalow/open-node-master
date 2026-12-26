"""IDE-007. Repair a missing versioned call after validating its ports and dependencies."""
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
        {"id": "sum", "op": "add", "inputs": ["seed", "missing"]},
        {"id": "out", "op": "display", "inputs": ["sum"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {"seed": {"x": 15, "y": 40}}}},
}


def candidate(name="m4", version=1, input_type="number", bad_output=False):
    # Even incompatible candidates are valid in isolation. Only the caller
    # requires a numeric parameter and a numeric return value.
    parameter = {"id": "arg", "op": {"param": {"index": 0, "ty": input_type}}}
    call = {"id": "offset", "op": {"call": {"id": "補正", "version": 2}}}
    if input_type != "number":
        output = {"id": "answer", "op": {"constant": 5}}
    elif bad_output:
        output = {"id": "answer", "op": "greater", "inputs": ["arg", "offset"]}
    else:
        output = {"id": "answer", "op": "add", "inputs": ["arg", "offset"]}
    return {
        "schema_version": 2, "graph": {"nodes": []}, "layout": {},
        "subgraphs": [
            {"id": "unrelated", "version": 1, "output": "n",
             "graph": {"nodes": [{"id": "n", "op": {"constant": 99}}]}},
            {"id": name, "version": version, "output": "answer",
             "graph": {"nodes": [parameter, call, output]}},
            {"id": "補正", "version": 2, "output": "n",
             "graph": {"nodes": [{"id": "n", "op": {"constant": 2}}]}},
        ],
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

    def upload(doc):
        # Every candidate has the requested filename. Authority comes from
        # the exported definition's exact ID, version and caller compatibility.
        page.set_input_files("#repairFile", {"name": "m4.onm", "mimeType": "application/json",
                                             "buffer": json.dumps(doc, ensure_ascii=False).encode()})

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
        assert repair.count() == 1 and "m4" in dialog.inner_text()
        labels.add(repair.inner_text())
        repair.click()
        expect(apply).to_be_disabled()
        for invalid in [candidate("m5"), candidate(version=2), candidate(input_type="bool"),
                        candidate(bad_output=True)]:
            count = len(workers)
            upload(invalid)
            page.wait_for_function("!!document.getElementById('repairError')?.textContent.trim()")
            assert error.is_visible() and apply.is_disabled() and len(workers) > count
            untouched()

        count = len(workers)
        upload(candidate())
        expect(apply).to_be_enabled(timeout=15000)
        assert len(workers) > count and not error.text_content().strip()
        untouched()
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[undo.length, redo.length, dirty, window.runRequests]") == [1, 0, True, 0]
        fixed = page.evaluate("project")
        assert fixed["graph"] == project["graph"]
        assert fixed["layout"]["onm3"]["main"] == project["layout"]["onm3"]["main"]
        assert sorted((d["id"], d["version"]) for d in fixed["subgraphs"]) == [("m4", 1), ("補正", 2)]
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
        assert page.evaluate("result?.outputs") == {"out": 8}, page.inner_text("#report")
        assert page.evaluate("window.runRequests") == 1

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en missing call repair, ID, version, input and output checks, closure, undo and explicit run")
