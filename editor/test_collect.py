"""Collect selected public values from a For loop in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

# State advances from 2 to 7. The public sample is ten times its distance
# from 6, so the accepted values include a negative number, zero and a positive.
fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "count", "op": {"constant": 5}},
        {"id": "initial", "op": {"constant": 2}},
        {"id": "loop", "op": {"for_loop": {"body": {"id": "step", "version": 1}}},
         "inputs": ["count", "initial"]},
        {"id": "history", "op": "history", "inputs": ["loop"]},
        {"id": "collect", "label": "選別 / Filter",
         "op": {"collect": {"accept": "keep"}}, "inputs": ["loop"]},
        {"id": "everything", "op": {"collect": {"value": "sample", "accept": "always"}},
         "inputs": ["loop"]},
        {"id": "last", "op": "display", "inputs": ["loop"]},
        {"id": "states", "op": "display", "inputs": ["history"]},
        {"id": "filtered", "op": "display", "inputs": ["collect"]},
        {"id": "samples", "op": "display", "inputs": ["everything"]},
    ]},
    "subgraphs": [{
        "id": "step", "version": 1, "output": "next", "stop": "done",
        "exports": ["sample", "keep", "reject", "always"],
        "graph": {"nodes": [
            {"id": "prior", "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "index", "op": {"param": {"index": 1, "ty": "number"}}},
            {"id": "one", "op": {"constant": 1}},
            {"id": "limit", "op": {"constant": 4}},
            {"id": "five", "op": {"constant": 5}},
            {"id": "six", "op": {"constant": 6}},
            {"id": "ten", "op": {"constant": 10}},
            {"id": "next", "op": "add", "inputs": ["prior", "one"]},
            {"id": "delta", "op": "subtract", "inputs": ["next", "six"]},
            {"id": "sample", "op": "multiply", "inputs": ["delta", "ten"]},
            {"id": "keep", "op": "greater", "inputs": ["next", "limit"]},
            {"id": "reject", "op": {"constant": False}},
            {"id": "always", "op": {"constant": True}},
            {"id": "done", "op": "greater", "inputs": ["next", "five"]},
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

    def load(name, data):
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def run(filtered, completed=5):
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {
            "last": 2 + completed,
            "states": [3, 4, 5, 6, 7][:completed],
            "filtered": filtered,
            "samples": [-30, -20, -10, 0, 10][:completed],
        }, page.inner_text("#report")

    def inspect_collect(value, accept):
        page.click('#nodes [data-id="collect"]')
        assert page.input_value("#collectValue") == value
        assert page.input_value("#collectAccept") == accept
        assert page.evaluate("typeOf(current(), 'collect')") == "array"

    def options(selector):
        return set(page.locator(selector + " option").evaluate_all("opts => opts.map(o => o.value)"))

    def apply(value, accept):
        page.select_option("#collectValue", value=value)
        page.select_option("#collectAccept", value=accept)
        page.click("#panel .primary")
        assert page.evaluate("node('collect').inputs") == ["loop"]

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        load("選別-" + language, json.dumps(fixture, ensure_ascii=False).encode("utf-8"))
        original = page.evaluate("project")
        run([5, 6, 7])
        inspect_collect("", "keep")
        assert options("#collectValue") == {"", "sample", "keep", "reject", "always"}
        assert options("#collectAccept") == {"", "always", "reject", "keep"}
        apply("", "")
        assert page.locator("#report.error").count()
        assert page.evaluate("project") == original
        assert page.evaluate("[undo.length, dirty]") == [0, False]
        apply("sample", "keep")
        switched = page.evaluate("project")
        assert switched["subgraphs"] == original["subgraphs"]
        run([-10, 0, 10])
        page.click("#undo")
        assert page.evaluate("project") == original
        run([5, 6, 7])
        page.click("#redo")
        assert page.evaluate("project") == switched
        run([-10, 0, 10])

        inspect_collect("sample", "keep")
        apply("sample", "reject")
        run([])
        page.click("#undo")
        assert page.evaluate("project") == switched
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        main = {n["id"]: n for n in json.loads(data)["graph"]["nodes"]}
        assert main["collect"]["op"] == {"collect": {"value": "sample", "accept": "keep"}}
        load("復元-" + language, data)
        inspect_collect("sample", "keep")
        run([-10, 0, 10])

        # Include the iteration that signals early exit, for both collectors.
        page.dblclick('#nodes [data-id="loop"]')
        page.check("#frameEarlyExit")
        page.select_option("#frameStop", value="done")
        page.click("#frameApply")
        page.click("#frameBack")
        run([-10, 0], completed=4)
        inspect_collect("sample", "keep")
        apply("", "keep")
        run([5, 6], completed=4)
        page.click('#nodes [data-id="count"]')
        page.fill("#constantValue", "0")
        page.click("#panel .primary")
        run([], completed=0)
        page.click("#undo")
        run([5, 6], completed=4)

        # A draft with private IDs must not silently fall back to the main
        # output or any Boolean. The invalid references remain editable.
        page.evaluate("""doc => {
            const target = doc.graph.nodes.find(n => n.id === "collect");
            target.op.collect = {value:"delta", accept:"done"};
            load(doc, "未解決");
        }""", fixture)
        page.click('#nodes [data-id="collect"]')
        assert page.input_value("#collectValue") == "delta"
        assert page.input_value("#collectAccept") == "done"
        page.click("#panel .primary")
        assert page.locator("#report.error").count()
        assert page.evaluate("[undo.length, dirty]") == [0, False]
        apply("sample", "keep")
        run([-10, 0, 10])

    assert not errors, errors
    browser.close()
    print("OK: ja/en conditional collection, main and exported values, independent history, undo and save")
