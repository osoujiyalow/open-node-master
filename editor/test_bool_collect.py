"""Collect Boolean state and public values with independent acceptance predicates."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

# Toggle the state on each iteration. Reject only the first iteration so
# that the accepted primary sequence begins with false and ends with true.
fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "count", "op": {"constant": 5}},
        {"id": "initial", "op": {"constant": False}},
        {"id": "loop", "op": {"for_loop": {"body": {"id": "step", "version": 1}}},
         "inputs": ["count", "initial"]},
        {"id": "pick", "op": {"collect": {"accept": "keep"}}, "inputs": ["loop"]},
        {"id": "indices", "op": {"collect": {"value": "i", "accept": "keep"}}, "inputs": ["loop"]},
        {"id": "chosen", "op": "display", "inputs": ["pick"]},
        {"id": "accepted", "op": "display", "inputs": ["indices"]},
        {"id": "final", "op": "display", "inputs": ["loop"]},
    ]},
    "subgraphs": [{
        "id": "step", "version": 1, "output": "next", "stop": "done",
        "exports": ["i", "prior", "keep", "none"],
        "graph": {"nodes": [
            {"id": "prior", "op": {"param": {"index": 0, "ty": "bool"}}},
            {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
            {"id": "zero", "op": {"constant": 0}},
            {"id": "two", "op": {"constant": 2}},
            {"id": "next", "label": "反転 / Toggle", "op": "bool_not", "inputs": ["prior"]},
            {"id": "keep", "op": "greater", "inputs": ["i", "zero"]},
            {"id": "none", "op": {"constant": False}},
            {"id": "done", "op": "greater", "inputs": ["i", "two"]},
        ]},
    }],
    "layout": {},
}


def tensor(*values):
    return {"shape": [str(len(values))], "values": list(values)}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def load(name, raw):
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": raw})
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def run(chosen, completed=5, extra=None):
        ty = "array" if isinstance(chosen, list) else {"bool_tensor": {"rank": 1}}
        assert page.evaluate("typeOf(current(), 'pick')") == ty
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        outputs = page.evaluate("result?.outputs")
        expected = {"chosen": chosen, "accepted": list(range(1, completed)),
                    "final": bool(completed % 2), **(extra or {})}
        assert outputs == expected, page.inner_text("#report")
        assert outputs["final"] is expected["final"]
        if isinstance(chosen, dict):
            assert all(type(v) is bool for v in outputs["chosen"]["values"])

    def choose(value, accept="keep"):
        page.click('#nodes [data-id="pick"]')
        page.select_option("#collectValue", value=value)
        page.select_option("#collectAccept", value=accept)
        page.click("#panel .primary")
        assert page.evaluate("node('pick').inputs") == ["loop"]

    primary = tensor(False, True, False, True)
    previous = tensor(True, False, True, False)
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        load("真偽値収集-" + language, json.dumps(fixture, ensure_ascii=False).encode("utf-8"))
        run(primary)
        choose("prior")
        run(previous)
        choose("i")
        run([1, 2, 3, 4])
        page.click("#undo")
        run(previous)
        page.click("#redo")
        run([1, 2, 3, 4])
        choose("none")
        run(tensor(False, False, False, False))
        choose("", "none")
        run(tensor())
        choose("")
        run(primary)

        # Iteration i=3 signals exit and its false state still belongs in the result.
        page.dblclick('#nodes [data-id="loop"]')
        page.check("#frameEarlyExit")
        page.select_option("#frameStop", value="done")
        page.click("#frameApply")
        page.click("#frameBack")
        early = tensor(False, True, False)
        run(early, 4)

        # Publishing one internal Boolean as both value and condition must
        # introduce a single export. The primary output remains private to its role.
        page.click('#nodes [data-id="loop"] .nodeTitle', button="right")
        page.click('#menu [data-action="collect-values"]')
        assert page.input_value("#collectionValue") == "next"
        assert not page.locator('#collectionAccept option[value="next"]').count()
        page.select_option("#collectionValue", value="done")
        page.select_option("#collectionAccept", value="done")
        page.click("#collectionApply")
        page.wait_for_selector("#collectionDialog", state="hidden")
        display, = page.evaluate("[...selected]")
        assert page.evaluate("project.subgraphs[0].exports") == ["i", "prior", "keep", "none", "done"]
        extra = {display: tensor(True)}
        run(early, 4, extra)
        choose("prior")
        run(tensor(True, False, True), 4, extra)

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        saved_doc = json.loads(data)
        main = {n["id"]: n for n in saved_doc["graph"]["nodes"]}
        assert main["pick"]["op"] == {"collect": {"value": "prior", "accept": "keep"}}
        assert saved_doc["subgraphs"][0]["exports"].count("done") == 1
        load("真偽値復元-" + language, data)
        run(tensor(True, False, True), 4, extra)
        page.click('#nodes [data-id="count"]')
        page.fill("#constantValue", "0")
        page.click("#panel .primary")
        run(tensor(), 0, {display: tensor()})
        page.click("#undo")
        run(tensor(True, False, True), 4, extra)

    assert not errors, errors
    browser.close()
    print("OK: ja/en Boolean collection, independent filters, empty shape, early exit, undo and save")
