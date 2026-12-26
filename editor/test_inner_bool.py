"""Edit true/false constants and use them as loop stop signals in the parent graph."""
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
    page.select_option("#example", label="early_exit")
    example = page.evaluate("project")
    loop = page.locator('#nodes [data-id="loop"]')
    dialog = page.locator("#loopConstantDialog")
    value = dialog.locator("select#loopConstantValue")
    apply = dialog.locator("#loopConstantApply")
    cancel = dialog.locator("#loopConstantCancel")
    stop = loop.locator('.innerTerminal[data-role="stop"]')

    def expand():
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()

    def snapshot():
        return page.evaluate("str([project,undo,redo,dirty,scope,frameTrail()])")

    def run(history):
        page.click("#run")
        page.wait_for_function("!job")
        expected = {"final": history[-1]}
        if lang == "ja":
            expected.update(history=history, completed=len(history))
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    labels = set()
    for lang in ("ja", "en"):
        doc = deepcopy(example)
        if lang == "en":
            page.click("#lang")
            owner = next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")
            owner["op"] = {"while_loop": {"body": owner["op"]["for_loop"]["body"],
                                          "max_iterations": 5}}
            owner["inputs"] = ["seed"]
            doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                      if n["id"] in ("seed", "loop", "final")]
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '真偽値 / Boolean')", doc)
        expand()
        run([3, 4, 5])
        original = page.evaluate("project")
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value="bool_constant")
        labels.add(page.locator("#innerAddKind option:checked").inner_text())
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        added = page.evaluate("project")
        identifier, = inner(added).keys() - inner(original).keys()
        assert inner(added)[identifier]["op"]["constant"] is False
        assert added["graph"] == original["graph"]
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        pencil = loop.locator(f'.loopConstantEdit[data-body-id="{identifier}"]')
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        pencil.click()
        assert not dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        pencil.click()
        assert value.input_value() == "false"
        assert sorted(value.locator("option").evaluate_all("opts => opts.map(o => o.value)")) == [
            "false", "true"
        ]
        value.select_option(value="true")
        page.dispatch_event("#search", "compositionstart")
        apply.click()
        assert dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")
        cancel.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        pencil.click()
        assert value.input_value() == "false"
        apply.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        pencil.click()
        value.select_option(value="true")
        apply.click()
        dialog.wait_for(state="hidden")
        changed = deepcopy(added)
        inner(changed)[identifier]["op"]["constant"] = True
        assert page.evaluate("project") == changed
        assert inner(page.evaluate("project"))[identifier]["op"]["constant"] is True
        run([3, 4, 5])  # An unwired Boolean must not affect the existing condition.

        loop.locator(f'.innerOutput[data-body-id="{identifier}"]').click()
        stop.click()
        connected = deepcopy(changed)
        connected["subgraphs"][0]["stop"] = identifier
        assert page.evaluate("project") == connected
        assert not page.evaluate("""id => {
            const loop = node("loop"), body = frameTarget(loop, 0);
            return canRemoveInnerNode(loop, body, body.graph.nodes.find(n => n.id === id));
        }""", identifier)
        assert page.evaluate("[scope, undo.length]") == [0, 3]
        run([3])
        page.click("#undo")
        assert page.evaluate("project") == changed
        run([3, 4, 5])
        page.click("#undo")
        assert page.evaluate("project") == added
        page.click("#undo")
        assert page.evaluate("project") == original
        for _ in range(3):
            page.click("#redo")
        assert page.evaluate("project") == connected
        assert not page.evaluate("""id => {
            const loop = node("loop"), body = frameTarget(loop, 0);
            return canRemoveInnerNode(loop, body, body.graph.nodes.find(n => n.id === id));
        }""", identifier)
        run([3])

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        serialized = json.loads(data)
        assert serialized["subgraphs"][0]["stop"] == identifier
        assert inner(serialized)[identifier]["op"]["constant"] is True
        name = "停止-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        run([3])
        expand()
        pencil.click()
        assert value.input_value() == "true"
        value.select_option(value="false")
        apply.click()
        dialog.wait_for(state="hidden")
        assert inner(page.evaluate("project"))[identifier]["op"]["constant"] is False
        assert page.evaluate("project.subgraphs[0].stop") == identifier
        if lang == "ja":
            run([3, 4, 5, 6, 7])
        else:
            # While with a false stop never completes before the safety limit.
            page.click("#run")
            page.wait_for_function("!job")
            assert "ITERATION_LIMIT" in page.inner_text("#report"), page.inner_text("#report")
        page.click("#undo")
        run([3])

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en Boolean loop constants, IME, undo, For early exit, While limit and reload")
