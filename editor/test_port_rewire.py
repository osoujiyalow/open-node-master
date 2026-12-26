"""SUB-002. Preview and move wires and custom bends by stable parameter ID."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def definition(version, left, right, first):
    return {
        "id": "差分", "version": version, "output": "delta",
        "graph": {"nodes": [
            {"id": left, "label": "温度" if version == 1 else "試料温度",
             "op": {"param": {"index": first, "ty": "number"}}},
            {"id": right, "label": "基準" if version == 1 else "基準温度",
             "op": {"param": {"index": 1 - first, "ty": "number"}}},
            {"id": "delta", "op": "subtract", "inputs": [left, right]},
        ]},
    }


project = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "hot", "op": {"constant": 9}},
        {"id": "cold", "op": {"constant": 3}},
        {"id": "invoke", "label": "温度差 / Difference", "op": {"call": {"id": "差分", "version": 1}},
         "inputs": ["hot", "cold"], "after": ["hot"]},
        {"id": "out", "op": "display", "inputs": ["invoke"]},
    ]},
    "subgraphs": [
        definition(1, "sample", "refTemp", 0),
        definition(2, "sample", "refTemp", 1),
        definition(3, "renamed", "refTemp", 1),
    ],
    "layout": {"wireRoutes": {"main": {
        '["hot","invoke",0]': [{"x": 222, "y": 66}],
        '["cold","invoke",1]': [{"x": 231, "y": 170}],
        '["invoke","out",0]': [{"x": 455, "y": 75}],
    }}},
}
updated = deepcopy(project)
changed = updated["graph"]["nodes"][2]
changed["op"]["call"]["version"] = 2
changed["inputs"] = ["cold", "hot"]
bends = updated["layout"]["wireRoutes"]["main"]
bends['["hot","invoke",1]'] = bends.pop('["hot","invoke",0]')
bends['["cold","invoke",0]'] = bends.pop('["cold","invoke",1]')

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(message, ...rest) {
            if (message?.run) window.runRequests++;
            return post.call(this, message, ...rest);
        };
    }""")
    dialog = page.locator("#rewireDialog")
    preview = dialog.locator("#rewirePreview")
    error = dialog.locator("#rewireError")
    apply = dialog.locator("#rewireApply")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def untouched():
        assert snapshot() == before
        assert page.evaluate("!job && !result && window.runRequests === 0")

    labels, diagnostics = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => { load(doc, '差分'); window.runRequests = 0; }", project)
        page.locator('#nodes [data-id="invoke"]').click()
        before = snapshot()
        page.select_option("#callTarget", index=2)
        page.click("#rewireOpen")
        dialog.wait_for()
        expect(error).not_to_have_text("")
        diagnostics.add(error.inner_text())
        expect(apply).to_be_disabled()
        untouched()
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        untouched()

        page.select_option("#callTarget", index=1)
        page.click("#rewireOpen")
        dialog.wait_for()
        labels.add(apply.inner_text())
        expect(apply).to_be_enabled()
        for word in ("sample", "refTemp", "hot", "cold"):
            expect(preview).to_contain_text(word)
        untouched()
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[undo.length, redo.length, dirty, window.runRequests]") == [1, 0, True, 0]
        assert page.evaluate("project") == updated, page.evaluate("project")
        page.click("#undo")
        assert page.evaluate("project") == project
        page.click("#redo")
        assert page.evaluate("project") == updated
        assert page.evaluate("!job && !result && window.runRequests === 0")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 6}, page.inner_text("#report")
        assert page.evaluate("window.runRequests") == 1

    assert len(labels) == len(diagnostics) == 2, (labels, diagnostics)
    assert not errors, errors
    browser.close()
    print("OK: ja/en port IDs, version change, rejected missing ID, custom routes, undo/redo, explicit run")
