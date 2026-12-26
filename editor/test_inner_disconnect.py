"""Disconnect one operand in the expanded loop, preserving sibling links and routes."""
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
    dialog = page.locator("#innerWireDialog")
    first = dialog.locator('[data-index="0"]')
    second = dialog.locator('[data-index="1"]')
    cancel = page.locator("#innerWireCancel")
    page.select_option("#example", label="early_exit")
    example = page.evaluate("project")
    step_key = page.evaluate("str(ref(project.subgraphs[0]))")
    left, right = '["state","next",0]', '["one","next",1]'
    example["layout"]["wireRoutes"] = {
        "main": {'["seed","loop",1]': [{"x": 213, "y": 152}]},
        step_key: {
            left: [{"x": 186, "y": 22}],
            right: [{"x": 203, "y": 100}, {"x": 205, "y": 50}],
            '["next","done",0]': [{"x": 418, "y": 44}],
        },
    }

    def expand():
        if not child.is_visible():
            loop.locator(".loopExpand").click()
        child.wait_for()

    def load(doc):
        page.evaluate("doc => load(doc, '解除 / Disconnect')", doc)
        expand()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def open_dialog(keyboard=False):
        if keyboard:
            child.press("Shift+F10")
        else:
            child.click(button="right")
        dialog.wait_for()
        assert first.is_visible() and second.is_visible()
        assert page.evaluate("scope") == 0
        assert not page.is_visible("#menu")

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {
            "completed": 3, "history": [3, 4, 5], "final": 5
        }, page.inner_text("#report")

    captions = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        load(example)
        run()
        before = snapshot()
        original = page.evaluate("project")
        page.dispatch_event("#search", "compositionstart")
        child.click(button="right")
        child.press("Shift+F10")
        assert not dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        open_dialog(keyboard=lang == "en")
        captions.add(cancel.inner_text())
        cancel.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        open_dialog(keyboard=lang == "ja")
        page.dispatch_event("#search", "compositionstart")
        second.click()
        assert dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")
        second.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        assert page.evaluate("expandedLoop === node('loop')")
        assert not loop.locator('svg path[data-source="one"][data-target="next"]').count()
        assert loop.locator('svg path[data-source="state"][data-target="next"]').count() == 1
        removed = page.evaluate("project")
        expected = deepcopy(original)
        inner(expected)["next"]["inputs"] = ["state"]
        del expected["layout"]["wireRoutes"][step_key][right]
        assert removed == expected
        page.click("#undo")
        assert page.evaluate("project") == original
        run()
        page.click("#redo")
        assert page.evaluate("project") == removed

        # Reconnecting should restore the calculation, not the deleted route.
        expand()
        loop.locator('.innerOutput[data-body-id="one"]').click()
        assert not loop.locator('.innerInput[data-body-id="next"][data-index="0"]').count()
        loop.locator('.innerInput[data-body-id="next"][data-index="1"]').click()
        assert page.evaluate("undo.length") == 2
        assert page.evaluate("project.graph") == original["graph"]
        assert page.evaluate("project.subgraphs") == original["subgraphs"]
        assert page.evaluate("project.layout.wireRoutes") == removed["layout"]["wireRoutes"]
        run()
        with page.expect_download() as saved:
            page.click("#save")
        doc = json.loads(saved.value.path().read_bytes())
        assert inner(doc)["next"]["inputs"] == ["state", "one"]
        assert doc["layout"]["wireRoutes"] == removed["layout"]["wireRoutes"]
    assert len(captions) == 2, captions

    # The same source on both pins has two independent routes. Removing the
    # first pin must leave an explicit gap, not shift the second operand.
    repeated = deepcopy(example)
    inner(repeated)["next"]["inputs"] = ["one", "one"]
    routes = repeated["layout"]["wireRoutes"][step_key]
    routes['["one","next",0]'] = routes.pop(left)
    load(repeated)
    open_dialog()
    first.click()
    dialog.wait_for(state="hidden")
    changed = page.evaluate("project")
    assert inner(changed)["next"]["inputs"] == ["", "one"]
    assert changed["layout"]["wireRoutes"][step_key] == {
        key: value for key, value in routes.items() if key != '["one","next",0]'
    }
    page.click("#undo")
    assert page.evaluate("project") == repeated

    shared = deepcopy(example)
    owner = next(n for n in shared["graph"]["nodes"] if n["id"] == "loop")
    shared["graph"]["nodes"].append({**deepcopy(owner), "id": "other"})
    load(shared)
    before = snapshot()
    child.click(button="right")
    assert not dialog.is_visible() and not page.is_visible("#menu")
    child.press("Shift+F10")
    assert not dialog.is_visible() and snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: ja/en inner disconnect, keyboard, IME, route pruning, undo, rewire, save and sharing")
