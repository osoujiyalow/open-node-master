"""Remove just the last unused fixed input on a single-owner For or While."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
key = '{"id":"step","version":1}'


def edge(source, index):
    return json.dumps([source, "loop", index], separators=(",", ":"))


def document(kind, spare=True):
    target = {"id": "step", "version": 1}
    op = ({"for_loop": {"body": target}} if kind == "for" else
          {"while_loop": {"body": target, "max_iterations": 5}})
    inputs = ["count", "seed"] if kind == "for" else ["seed"]
    body = {
        "id": "step", "version": 1, "output": "next",
        "graph": {"nodes": [
            {"id": "state", "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
            {"id": "one", "op": {"constant": 1}},
            {"id": "next", "op": "add", "inputs": ["state", "one"]},
            {"id": "limit", "op": {"constant": 4}},
            {"id": "done", "op": "greater", "inputs": ["next", "limit"]},
        ]},
    }
    if kind == "while":
        body["stop"] = "done"
    if spare:
        inputs += ["stepSize", "spare"]
        # Storage order deliberately differs from formal index order.
        body["graph"]["nodes"].insert(0, {
            "id": "unused", "label": "予備 / Spare", "op": {"param": {"index": 3, "ty": "number"}},
        })
        body["graph"]["nodes"].append({
            "id": "increment", "op": {"param": {"index": 2, "ty": "number"}},
        })
        body["graph"]["nodes"][4]["inputs"][1] = "increment"
    routes = {edge(source, i): [{"x": 235, "y": 80 + i * 16}] for i, source in enumerate(inputs)}
    routes['["loop","out",0]'] = [{"x": 720, "y": 88}]
    positions = {"next": {"x": 480, "y": 88}}
    if spare:
        positions["unused"] = {"x": 22, "y": 50}
    return {
        "schema_version": 2,
        "graph": {"nodes": [
            {"id": "count", "op": {"constant": 3}},
            {"id": "seed", "op": {"constant": 2}},
            {"id": "stepSize", "op": {"constant": 1}},
            {"id": "spare", "op": {"constant": 23}},
            {"id": "loop", "op": op, "inputs": inputs},
            {"id": "out", "op": "display", "inputs": ["loop"]},
        ]},
        "subgraphs": [body],
        "layout": {"wireRoutes": {"main": routes}, "onm3": {key: positions}},
    }


def removed(doc):
    updated = deepcopy(doc)
    inputs = updated["graph"]["nodes"][4]["inputs"]
    assert inputs.pop() == "spare"
    assert updated["subgraphs"][0]["graph"]["nodes"].pop(0)["id"] == "unused"
    del updated["layout"]["wireRoutes"]["main"][edge("spare", len(inputs))]
    del updated["layout"]["onm3"][key]["unused"]
    return updated


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes [data-id="loop"]')
    remove = owner.locator(".loopRemoveInput")

    def expand(doc):
        page.evaluate("doc => load(doc, '固定入力 / Fixed input')", doc)
        owner.locator(".loopExpand").click()
        owner.locator(".loopInlet").wait_for(state="visible")
        assert page.evaluate("project") == doc

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 5}, page.inner_text("#report")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        for kind in ("for", "while"):
            expand(document(kind, spare=False))
            expect(remove).not_to_be_visible()
            for reason in ("shared", "wire", "order", "output", "export"):
                blocked = document(kind)
                body = blocked["subgraphs"][0]
                if reason == "shared":
                    other = deepcopy(blocked["graph"]["nodes"][4])
                    other["id"] = "other"
                    blocked["graph"]["nodes"].append(other)
                elif reason == "wire":
                    body["graph"]["nodes"][4]["inputs"][1] = "unused"
                elif reason == "order":
                    body["graph"]["nodes"][4]["after"] = ["unused"]
                elif reason == "output":
                    body["output"] = "unused"
                else:
                    body["exports"] = ["unused"]
                expand(blocked)
                expect(remove).not_to_be_visible()
                assert page.evaluate("!dirty && !undo.length && !redo.length"), reason

            original = document(kind)
            expected = removed(original)
            expand(original)
            expect(remove).to_be_visible()
            labels.add(remove.inner_text())
            with page.expect_download():
                page.click("#save")
            expect(remove).to_be_visible()
            page.evaluate("selected = new Set(['loop'])")
            for control in (remove, owner.locator(".loopInlet")):
                control.press("Delete")
                assert page.evaluate("project") == original
                assert page.evaluate("!undo.length")
            remove.click()
            assert page.evaluate("project") == expected, page.evaluate("project")
            assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
            expect(remove).not_to_be_visible()
            run()
            page.click("#undo")
            assert page.evaluate("project") == original
            run()
            page.click("#redo")
            assert page.evaluate("project") == expected
            run()

    assert len(labels) >= 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en unused trailing For/While input, protected references, custom routes, undo/redo, run")
