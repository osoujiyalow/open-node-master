"""Remove isolated nodes from a single-use loop without disturbing its other data."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def inner(doc):
    return {n["id"]: n for n in doc["subgraphs"][0]["graph"]["nodes"]}


def owner(doc):
    return next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    example = page.evaluate("project")
    key = page.evaluate("libraryKey(project.subgraphs[0])")
    example["layout"]["onm3"] = {key: {"one": {"x": 45, "y": 56}}}
    example["layout"]["wireRoutes"] = {key: {'["one","next",1]': [{"x": 211, "y": 14}]}}
    loop = page.locator('#nodes [data-id="loop"]')
    dialog = page.locator("#innerRemoveDialog")
    cancel = dialog.locator("#innerRemoveCancel")
    apply = dialog.locator("#innerRemoveApply")

    def child(identifier):
        return loop.locator(f'.loopBodyNode[data-body-id="{identifier}"]')

    def load(doc):
        page.evaluate("doc => load(doc, '削除 / Remove')", doc)
        loop.locator(".loopExpand").click()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def insert(operation):
        original = page.evaluate("project")
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value=operation)
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        current = page.evaluate("project")
        added, = inner(current).keys() - inner(original).keys()
        assert added in current["layout"]["onm3"][key]
        return added

    def gesture(identifier, keyboard):
        if keyboard:
            child(identifier).press("Shift+F10")
        else:
            child(identifier).click(button="right")

    def protected(identifier):
        before = snapshot()
        for keyboard in (False, True):
            gesture(identifier, keyboard)
            assert not dialog.is_visible() and not page.is_visible("#menu"), identifier
            # A connected operand may still offer the separate wire dialog.
            if page.is_visible("#innerWireDialog"):
                page.click("#innerWireCancel")
                page.wait_for_selector("#innerWireDialog", state="hidden")
            assert snapshot() == before, identifier

    def save():
        with page.expect_download() as saved:
            page.click("#save")
        return json.loads(saved.value.path().read_bytes())

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    labels = set()
    for lang, operation in [("ja", "constant"), ("en", "add")]:
        doc = deepcopy(example)
        expected = {"final": 5}
        if lang == "ja":
            expected.update(completed=3, history=[3, 4, 5])
        else:
            page.click("#lang")
            n = owner(doc)
            n["op"] = {"while_loop": {"body": n["op"]["for_loop"]["body"], "max_iterations": 5}}
            n["inputs"] = ["seed"]
            doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                      if n["id"] in ("seed", "loop", "final")]
        assert page.locator("html").get_attribute("lang") == lang
        load(doc)
        run(expected)
        saved = save()
        original = page.evaluate("project")
        identifier = insert(operation)
        added = page.evaluate("project")
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        gesture(identifier, False)
        gesture(identifier, True)
        assert not dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        gesture(identifier, lang == "en")
        dialog.wait_for()
        labels.add(cancel.inner_text())
        assert snapshot() == before
        cancel.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        gesture(identifier, lang == "ja")
        dialog.wait_for()
        page.dispatch_event("#search", "compositionstart")
        apply.click()
        assert dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 2, 0]
        assert page.evaluate("expandedLoop === node('loop')")
        assert not child(identifier).count()
        assert page.evaluate("project") == original
        page.click("#undo")
        assert page.evaluate("project") == added
        page.click("#redo")
        assert page.evaluate("project") == original
        run(expected)
        assert save() == saved

    assert len(labels) == 2, labels
    load(example)
    # i is an unconnected parameter. one feeds next, and next has incoming wires.
    for identifier in ("i", "one", "next"):
        protected(identifier)
    added_id = insert("constant")
    draft = page.evaluate("project")
    for reason in ("shared", "output", "stop", "export", "after", "predecessor", "route"):
        doc = deepcopy(draft)
        body = doc["subgraphs"][0]
        if reason == "shared":
            doc["graph"]["nodes"].append({**deepcopy(owner(doc)), "id": "other"})
        elif reason == "export":
            body["exports"] = [added_id]
        elif reason == "after":
            inner(doc)["one"]["after"] = [added_id]
        elif reason == "predecessor":
            inner(doc)[added_id]["after"] = ["one"]
        elif reason == "route":
            edge = json.dumps([added_id, "next", 1], separators=(",", ":"))
            doc["layout"]["wireRoutes"][key][edge] = [{"x": 192, "y": 48}]
        else:
            body[reason] = added_id
        load(doc)
        protected(added_id)

    # A breakpoint created after the dialog opens invalidates the action.
    load(draft)
    before = snapshot()
    gesture(added_id, False)
    dialog.wait_for()
    page.evaluate("id => dbg.breaks.set(debugKey(project.subgraphs[0], id), true)", added_id)
    apply.click()
    assert dialog.is_visible() and snapshot() == before
    assert dialog.locator('[role="alert"]').inner_text()
    cancel.click()
    protected(added_id)
    page.evaluate("() => dbg.breaks.clear()")

    # Exercise the full palette while keeping the dialog gestures above
    # representative of both kinds of node.
    load(example)
    page.evaluate("""() => {
        const loop = node("loop"), body = frameTarget(loop, 0);
        const operations = [
            "bool_constant", "text_constant", "array_constant",
            "add", "subtract", "multiply", "divide", "greater", "negate",
            "absolute", "reciprocal", "bool_and", "bool_or", "bool_xor", "bool_not",
            "concat", "length", "byte_length", "size", "sum", "index", "append"
        ];
        const original = str(project);
        for (const kind of operations) {
            const id = addInnerNode(loop, body, kind);
            const child = body.graph.nodes.find(n => n.id === id);
            removeInnerNode(loop, body, child);
            if (str(project) !== original) throw Error("Unexpected data change: " + kind);
        }
    }""")
    assert not errors, errors
    browser.close()
    print("OK: remove isolated inner nodes, ja/en, IME, keyboard, undo, save and protected nodes")
