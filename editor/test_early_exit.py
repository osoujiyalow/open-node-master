"""Test explicit For early exit, history and iteration count in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

# The body already has a stop result. For must ignore it until explicitly enabled.
fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "count", "op": {"constant": 5}},
        {"id": "initial", "op": {"constant": 2}},
        {"id": "loop", "op": {"for_loop": {"body": {"id": "step", "version": 1}}},
         "inputs": ["count", "initial"]},
        {"id": "history", "op": "history", "inputs": ["loop"]},
        {"id": "iterations", "op": "iterations", "inputs": ["loop"]},
        {"id": "last", "op": "display", "inputs": ["loop"]},
        {"id": "values", "op": "display", "inputs": ["history"]},
        {"id": "completed", "op": "display", "inputs": ["iterations"]},
    ]},
    "subgraphs": [{
        "id": "step", "version": 1, "output": "next", "stop": "done",
        "graph": {"nodes": [
            {"id": "prior", "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "index", "op": {"param": {"index": 1, "ty": "number"}}},
            {"id": "one", "op": {"constant": 1}},
            {"id": "limit", "op": {"constant": 4}},
            {"id": "next", "op": "add", "inputs": ["prior", "one"]},
            {"id": "done", "label": "停止判定 / Stop test", "op": "greater", "inputs": ["next", "limit"]},
            {"id": "immediate", "op": {"constant": True}},
        ]},
    }],
    "layout": {},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    stop = page.locator('.loopFrame button.loopTerminal[data-role="stop"]')
    early = page.locator("#frameEarlyExit")

    def load(name, raw):
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": raw})
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def run():
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def expect_history(values):
        outputs = run()
        assert outputs == {"last": values[-1] if values else 2,
                           "values": values, "completed": len(values)}, outputs
        assert type(outputs["completed"]) in (int, float)

    def open_frame(node):
        page.dblclick(f'#nodes [data-id="{node}"]')
        page.wait_for_selector("#frameApply")

    def check_shared_body(language):
        shared = json.loads(json.dumps(fixture))
        shared["graph"]["nodes"].extend([
            {"id": "full", "op": {"for_loop": {"body": {"id": "step", "version": 1}}},
             "inputs": ["count", "initial"]},
            {"id": "full_count", "op": "iterations", "inputs": ["full"]},
            {"id": "other_count", "op": "display", "inputs": ["full_count"]},
            {"id": "other_last", "op": "display", "inputs": ["full"]},
        ])
        load("共有-" + language, json.dumps(shared, ensure_ascii=False).encode("utf-8"))
        original = page.evaluate("project")
        open_frame("loop")
        early.check()
        assert page.input_value("#frameStop") == "done"
        page.click("#frameApply")
        expected = {"last": 5, "values": [3, 4, 5], "completed": 3,
                    "other_last": 7, "other_count": 5}
        assert run() == expected
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]

        # Editing the common stop ID would affect both owners. Rejected edits
        # must leave the single successful checkbox change as the only undo.
        snapshot = "str([project, undo, redo, dirty])"
        before = page.evaluate(snapshot)
        page.select_option("#frameStop", value="immediate")
        page.click("#frameApply")
        assert page.locator("#report.error").count()
        assert page.evaluate(snapshot) == before
        assert run() == expected
        page.click('#nodes [data-id="done"]')
        page.keyboard.press("Delete")
        assert page.locator("#report.error").count()
        assert page.evaluate(snapshot) == before
        assert run() == expected
        page.click("#undo")
        assert page.evaluate("project") == original
        assert run() == dict(expected, last=7, values=[3, 4, 5, 6, 7], completed=5)

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        check_shared_body(language)
        load("反復-" + language, json.dumps(fixture, ensure_ascii=False).encode("utf-8"))
        original = page.evaluate("project")
        assert page.evaluate("typeOf(current(), 'iterations')") == "number"
        expect_history([3, 4, 5, 6, 7])
        open_frame("loop")
        assert not early.is_checked()
        assert not stop.count()
        early.check()
        page.select_option("#frameStop", value="done")
        page.click("#frameApply")
        assert stop.is_visible()
        enabled = page.evaluate("project")
        expect_history([3, 4, 5])

        page.click("#undo")
        assert page.evaluate("project") == original
        assert not early.is_checked()
        expect_history([3, 4, 5, 6, 7])
        page.click("#redo")
        assert page.evaluate("project") == enabled
        assert early.is_checked()
        expect_history([3, 4, 5])

        # Disabling the option leaves the body stop port available for reuse.
        early.uncheck()
        page.click("#frameApply")
        assert not stop.count()
        assert page.evaluate("current().stop") == "done"
        expect_history([3, 4, 5, 6, 7])
        page.click("#undo")
        assert page.evaluate("project") == enabled
        page.click("#frameBack")

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        doc = json.loads(data)
        main = {n["id"]: n for n in doc["graph"]["nodes"]}
        assert main["loop"]["op"]["for_loop"]["early_exit"] is True
        assert doc["subgraphs"][0]["stop"] == "done"
        assert main["iterations"]["op"] == "iterations"
        assert main["iterations"]["inputs"] == ["loop"]
        load("復元-" + language, data)
        expect_history([3, 4, 5])

        page.click('#nodes [data-id="loop"] .loopExpand')
        page.click('.loopBodyNode.loopStop[data-body-id="done"]')
        assert early.is_checked() and page.input_value("#frameStop") == "done"
        # A single owner can remove and undo its stop without a dangling ID.
        before_delete = page.evaluate("project")
        page.click('#nodes [data-id="done"]')
        page.keyboard.press("Delete")
        assert page.evaluate("!node('done') && current().stop == null")
        assert page.input_value("#frameStop") == ""
        page.click("#undo")
        assert page.evaluate("project") == before_delete
        assert page.input_value("#frameStop") == "done"
        expect_history([3, 4, 5])
        page.select_option("#frameStop", value="immediate")
        page.click("#frameApply")
        expect_history([3])
        page.click("#frameBack")
        page.click('#nodes [data-id="count"]')
        page.fill("#constantValue", "0")
        page.click("#panel .primary")
        expect_history([])
        page.click("#undo")
        expect_history([3])

        page.select_option("#example", label="warmup")
        open_frame("run")
        open_frame("settled")
        assert not early.count()
        assert stop.is_visible()
        assert page.input_value("#frameStop") == "done"
        assert page.input_value("#frameMax") == "12"
        assert run()["reading_c"] == [27.5, 0.5]

    assert not errors, errors
    browser.close()
    print("OK: ja/en For opt-in stop, inclusive history, iteration count, undo, save and While")
