"""Add an inner node and rewire it without leaving the parent diagram."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
kinds = {
    "constant", "bool_constant", "text_constant", "array_constant", "add", "subtract", "multiply", "divide", "greater",
    "negate", "absolute", "reciprocal", "bool_and", "bool_or", "bool_xor",
    "bool_not", "concat", "length", "byte_length", "size", "sum", "index", "append",
}


def inner(doc):
    return {n["id"]: n for n in doc["subgraphs"][0]["graph"]["nodes"]}


def parent_loop(doc):
    return next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes [data-id="loop"]')
    child = loop.locator('.loopBodyNode[data-body-id="next"]')
    add = loop.locator(".loopAddNode")
    dialog = page.locator("#innerAddDialog")
    kind = dialog.locator("#innerAddKind")
    apply = dialog.locator("#innerAddApply")
    cancel = dialog.locator("#innerAddCancel")
    page.select_option("#example", label="early_exit")
    example = page.evaluate("project")

    def expand():
        if not child.is_visible():
            loop.locator(".loopExpand").click()
        child.wait_for()

    def load(doc):
        page.evaluate("doc => load(doc, '枠内追加 / Add inside loop')", doc)
        assert not add.is_visible()
        expand()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def insert(operation):
        previous = page.evaluate("project")
        add.click()
        kind.select_option(value=operation)
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("scope === 0 && expandedLoop === node('loop')")
        current = page.evaluate("project")
        assert current["graph"] == previous["graph"]
        new = inner(current)
        added_id, = new.keys() - inner(previous).keys()
        assert all(new[key] == n for key, n in inner(previous).items())
        expected = {"constant": {"constant": 0}, "bool_constant": {"constant": False}, "text_constant": {"constant": ""},
                    "array_constant": {"constant": []}}
        assert new[added_id]["op"] == expected.get(operation, operation)
        assert not any(new[added_id].get("inputs", []))
        assert loop.locator(f'.loopBodyNode[data-body-id="{added_id}"]').is_visible()
        return added_id

    labels = set()
    for lang in ("ja", "en"):
        doc = deepcopy(example)
        initial, updated = {"final": 5}, {"final": 6}
        if lang == "ja":
            initial.update(completed=3, history=[3, 4, 5])
            updated.update(completed=2, history=[4, 6])
        else:
            page.click("#lang")
            # Exercise an equivalent While without For-specific result nodes.
            owner = parent_loop(doc)
            owner["op"] = {"while_loop": {"body": owner["op"]["for_loop"]["body"],
                                          "max_iterations": 5}}
            owner["inputs"] = ["seed"]
            doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                      if n["id"] in ("seed", "loop", "final")]
        assert page.locator("html").get_attribute("lang") == lang
        load(doc)
        run(initial)
        original = page.evaluate("project")
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        add.click()
        assert not dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        add.click()
        dialog.wait_for()
        labels.add(cancel.inner_text())
        available = kind.locator("option").evaluate_all("opts => opts.map(o => o.value).filter(Boolean)")
        assert set(available) == kinds and len(available) == len(kinds)
        kind.select_option(value="append")
        page.dispatch_event("#search", "compositionstart")
        apply.click()
        assert dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")
        cancel.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        # A newly added binary operation has two free operands. One undo
        # removes the entire draft including its layout entry.
        binary = insert("add")
        loop.locator('.innerOutput[data-body-id="one"]').click()
        assert loop.locator(f'.innerInput[data-body-id="{binary}"]').count() == 2
        page.keyboard.press("Escape")
        page.click("#undo")
        assert page.evaluate("project") == original
        expand()

        identifier = insert("constant")
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        added = page.evaluate("project")
        page.click("#undo")
        assert page.evaluate("project") == original
        page.click("#redo")
        assert page.evaluate("project") == added
        expand()
        loop.locator(f'.loopConstantEdit[data-body-id="{identifier}"]').click()
        assert page.input_value("#loopConstantValue") == "0"
        page.fill("#loopConstantValue", "2")
        page.click("#loopConstantApply")
        assert inner(page.evaluate("project"))[identifier]["op"] == {"constant": 2}
        child.click(button="right")
        page.click('#innerWireDialog [data-index="1"]')
        loop.locator(f'.innerOutput[data-body-id="{identifier}"]').click()
        loop.locator('.innerInput[data-body-id="next"][data-index="1"]').click()
        assert page.evaluate("[scope, undo.length]") == [0, 4]
        assert page.evaluate("project.graph") == original["graph"]
        assert inner(page.evaluate("project"))["next"]["inputs"] == ["state", identifier]
        run(updated)
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        saved_doc = json.loads(data)
        assert parent_loop(saved_doc)["inputs"] == parent_loop(original)["inputs"]
        assert inner(saved_doc)[identifier]["op"] == {"constant": 2}
        assert inner(saved_doc)["next"]["inputs"] == ["state", identifier]
        name = "追加-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        run(updated)

    assert len(labels) == 2, labels
    shared = deepcopy(example)
    shared["graph"]["nodes"].append({**deepcopy(parent_loop(shared)), "id": "other"})
    load(shared)
    before = snapshot()
    if add.is_visible() and add.is_enabled():
        add.click()
    assert not dialog.is_visible() and snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: add inside For and While, ja/en, IME, undo, edit and rewire, reload and sharing")
