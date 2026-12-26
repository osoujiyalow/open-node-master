"""Disconnect dangling For/While operands without touching live or replacement wires."""
from copy import deepcopy
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML

missing = "測定値"
body_key = '{"id":"計測","version":2}'
lost_route = '["測定値","next",0]'
live_route = '["one","next",1]'


def fixture(kind):
    body = {"id": "計測", "version": 2, "output": "next", "graph": {"nodes": [
        {"id": "state", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
        {"id": "one", "op": {"constant": 1}},
        {"id": "ready", "op": {"constant": True}},
        {"id": "next", "op": "add", "inputs": [missing, "one"], "after": ["ready"]},
    ]}}
    config = {"body": {"id": "計測", "version": 2}}
    inputs = ["seed"]
    if kind == "for_loop":
        inputs.insert(0, "count")
    else:
        body["stop"] = "ready"
        config["max_iterations"] = 4
    old = deepcopy(body)
    old["version"] = 1
    old["graph"]["nodes"].append({"id": missing, "op": {"constant": 1}})
    # A namesake in Main or revision 1 cannot satisfy revision 2's missing input.
    return {
        "schema_version": 2, "subgraphs": [old, body],
        "graph": {"nodes": [
            {"id": "seed", "op": {"constant": 2}},
            {"id": "count", "op": {"constant": 3}},
            {"id": missing, "op": {"constant": 99}},
            {"id": "loop", "op": {kind: config}, "inputs": inputs},
            {"id": "final", "op": "display", "inputs": ["loop"]},
        ]},
        "layout": {"wireRoutes": {body_key: {
            lost_route: [{"x": 182, "y": 32}],
            live_route: [{"x": 214, "y": 110}],
        }}},
    }


def operand(doc):
    return next(n for n in doc["subgraphs"][1]["graph"]["nodes"] if n["id"] == "next")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes .node[data-id="loop"]')
    child = loop.locator('.loopBodyNode[data-body-id="next"]')
    stub = loop.locator('svg path.missingSource[data-target="next"]')
    sibling = loop.locator('svg path[data-source="one"][data-target="next"][data-index="1"]')
    dialog = page.locator("#innerWireDialog")
    first = dialog.locator('button[data-index="0"]')
    second = dialog.locator('button[data-index="1"]')
    search = page.locator("#search")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail(), result])")

    def expand():
        if not child.is_visible():
            loop.locator(".loopExpand").click()
        expect(child).to_be_visible()

    def load(doc):
        page.evaluate("doc => load(doc, '内部入力の修復 / Repair')", doc)
        expand()

    def open_dialog(keyboard=False):
        if keyboard:
            child.press("Shift+F10")
        else:
            child.click(button="right")
        expect(dialog).to_be_visible()
        expect(page.locator("#menu")).to_be_hidden()
        assert page.evaluate("scope === 0 && !wire")

    def check_missing(button, index):
        expect(button).to_be_visible()
        expect(button).to_contain_text(warning)
        expect(button).to_contain_text(missing)
        expect(button).to_contain_text(("入力 " if lang == "ja" else "Input ") + str(index + 1))

    def stale(script):
        load(original)
        open_dialog()
        # Keep the original button mounted to exercise commit-time validation.
        page.evaluate("""() => {
            const list = defs()[1].graph.nodes, target = list.find(n => n.id === "next");
        """ + script + "}")
        before = snapshot()
        first.click()
        assert snapshot() == before
        if dialog.is_visible():
            page.click("#innerWireCancel")
        dialog.wait_for(state="detached")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        warning = "接続元が見つかりません" if lang == "ja" else "Missing source"
        for kind in ("for_loop", "while_loop"):
            original = fixture(kind)
            load(original)
            expect(stub).to_have_attribute("data-index", "0")
            expect(sibling).to_have_count(1)
            before = snapshot()
            search.dispatch_event("compositionstart")
            child.click(button="right")
            child.press("Shift+F10")
            expect(dialog).to_be_hidden()
            search.dispatch_event("compositionend")
            assert snapshot() == before

            open_dialog(keyboard=lang == "en")
            check_missing(first, 0)
            expect(second).to_contain_text("one")
            expect(second).not_to_contain_text(warning)
            page.click("#innerWireCancel")
            dialog.wait_for(state="detached")
            assert snapshot() == before

            open_dialog(keyboard=lang == "ja")
            search.dispatch_event("compositionstart")
            first.click()
            expect(dialog).to_be_visible()
            assert snapshot() == before
            search.dispatch_event("compositionend")
            first.click()
            dialog.wait_for(state="detached")
            expect(child).to_be_visible()
            expect(stub).to_have_count(0)
            expect(sibling).to_have_count(1)
            changed = deepcopy(original)
            operand(changed)["inputs"] = ["", "one"]
            del changed["layout"]["wireRoutes"][body_key][lost_route]
            assert page.evaluate("project") == changed
            assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
            page.click("#undo")
            assert page.evaluate("project") == original
            expand()
            expect(stub).to_have_count(1)
            page.click("#redo")
            assert page.evaluate("project") == changed
            expand()
            expect(stub).to_have_count(0)

            # An empty first pin creates no choice. The only remaining pin is
            # unresolved, so the debug menu must still offer Disconnect.
            only = fixture(kind)
            only["layout"] = {}
            operand(only)["inputs"] = ["", missing]
            load(only)
            before = snapshot()
            open_dialog()
            expect(first).to_have_count(0)
            check_missing(second, 1)
            page.click("#innerWireCancel")
            dialog.wait_for(state="detached")
            page.click("#debugToggle")
            child.click(button="right")
            edit = page.locator("#innerDebugMenu #innerEdit")
            expect(edit).to_be_visible()
            edit.click()
            expect(dialog).to_be_visible()
            expect(first).to_have_count(0)
            check_missing(second, 1)
            assert snapshot() == before
            second.click()
            dialog.wait_for(state="detached")
            expect(stub).to_have_count(0)
            cleared = deepcopy(only)
            operand(cleared)["inputs"] = []
            assert page.evaluate("project") == cleared
            page.click("#undo")
            assert page.evaluate("project") == only

            shared = deepcopy(original)
            owner = next(n for n in shared["graph"]["nodes"] if n["id"] == "loop")
            shared["graph"]["nodes"].append({**deepcopy(owner), "id": "other"})
            load(shared)
            before = snapshot()
            child.click(button="right")
            child.press("Shift+F10")
            expect(dialog).to_be_hidden()
            assert snapshot() == before

            stale('list.push({id:"測定値",op:{constant:10}});')
            stale('target.inputs[0] = "差替え";')
            stale('target.inputs[0] = "state";')
            stale('list[list.indexOf(target)] = clone(target);')
            stale('nodes().push({...clone(node("loop")),id:"other"});')

    assert not errors, errors
    browser.close()
    print("OK: ja/en For and While missing inputs, one-slot repair, debug menu, routes, IME, undo and stale actions")
