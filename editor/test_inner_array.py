"""Validate numeric JSON arrays in loop bodies and feed their sum into the next state."""
from copy import deepcopy
import json
import math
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
    value = dialog.locator("textarea#loopConstantValue")
    apply = dialog.locator("#loopConstantApply")
    cancel = dialog.locator("#loopConstantCancel")
    output = loop.locator('.innerTerminal[data-role="output"]')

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
        page.evaluate("doc => load(doc, '数値配列 / Array')", doc)
        expand()
        run([3, 4, 5])
        original = page.evaluate("project")
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value="array_constant")
        labels.add(page.locator("#innerAddKind option:checked").inner_text())
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        added = page.evaluate("project")
        identifier, = inner(added).keys() - inner(original).keys()
        assert inner(added)[identifier]["op"]["constant"] == []
        assert added["graph"] == original["graph"]
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        pencil = loop.locator(f'.loopConstantEdit[data-body-id="{identifier}"]')
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        pencil.click()
        assert not dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        pencil.click()
        assert json.loads(value.input_value()) == []
        data_input = " [ -0,\n 1.25, -2.5, 7.25e0 ] "
        numbers = [-0.0, 1.25, -2.5, 7.25]

        def negative_zero():
            return page.evaluate("""id => Object.is(project.subgraphs[0].graph.nodes
                .find(n => n.id === id).op.constant[0], -0)""", identifier)

        value.fill(data_input)
        value.dispatch_event("compositionstart")
        apply.click()
        assert dialog.is_visible() and snapshot() == before
        value.dispatch_event("compositionend")
        cancel.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        pencil.click()
        assert json.loads(value.input_value()) == []
        apply.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        pencil.click()
        for invalid in ["", "null", "{}", "1", "[1,]", "[[1]]", "[false]", "[1,null]",
                        '["2"]', "[1e309]", "[-1e309]", "[NaN]", "[Infinity]", "[１,２]"]:
            value.fill(invalid)
            apply.click()
            assert dialog.is_visible() and snapshot() == before, invalid
        if lang == "ja":
            # Fits the JS draft but exceeds 8 MiB when Rust encodes f64 values.
            value.evaluate("""el => {
                el.hidden = true;
                el.value = "[" + "1234567,".repeat(999999) + "1234567]";
            }""")
            apply.click()
            page.wait_for_function('!document.querySelector("#loopConstantApply").disabled')
            assert dialog.is_visible() and snapshot() == before
            assert "LIMIT" in page.inner_text("#loopConstantError"), page.inner_text("#loopConstantError")
            value.evaluate('el => { el.value = ""; el.hidden = false; }')
        value.fill(data_input)
        apply.click()
        dialog.wait_for(state="hidden")
        changed = deepcopy(added)
        inner(changed)[identifier]["op"]["constant"] = numbers
        assert page.evaluate("project") == changed
        assert negative_zero()
        assert page.evaluate("[scope, undo.length]") == [0, 2]
        run([3, 4, 5])
        page.click("#undo")
        assert page.evaluate("project") == added
        page.click("#undo")
        assert page.evaluate("project") == original
        page.click("#redo")
        page.click("#redo")
        assert page.evaluate("project") == changed
        assert negative_zero()

        expand()
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value="sum")
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        total, = inner(page.evaluate("project")).keys() - inner(changed).keys()
        loop.locator(f'.innerOutput[data-body-id="{identifier}"]').click()
        loop.locator(f'.innerInput[data-body-id="{total}"][data-index="0"]').click()
        wired = page.evaluate("project")
        assert inner(wired)[total]["inputs"] == [identifier]
        loop.locator(f'.innerOutput[data-body-id="{total}"]').click()
        output.click()
        connected = deepcopy(wired)
        connected["subgraphs"][0]["output"] = total
        assert page.evaluate("project") == connected
        assert connected["graph"] == original["graph"]
        assert page.evaluate("[scope, undo.length]") == [0, 5]
        # The original stop comparison still sees seed + 1, then total + 1.
        run([6, 6])
        page.click("#undo")
        assert page.evaluate("project") == wired
        run([3, 4, 5])
        page.click("#redo")
        assert page.evaluate("project") == connected

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        serialized = json.loads(data.decode("utf-8"), parse_int=float)
        assert serialized["subgraphs"][0]["output"] == total
        assert inner(serialized)[identifier]["op"]["constant"] == numbers
        assert math.copysign(1, inner(serialized)[identifier]["op"]["constant"][0]) == -1
        name = "数値配列-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        run([6, 6])
        expand()
        pencil.click()
        assert negative_zero()
        displayed = json.loads(value.input_value(), parse_int=float)
        assert displayed == numbers and math.copysign(1, displayed[0]) == -1
        before = snapshot()
        value.fill("[-0.0,1.25,-2.50,7.25]")
        apply.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        # A sign-only zero change must be observable and undoable.
        pencil.click()
        value.fill("[0,1.25,-2.5,7.25]")
        apply.click()
        dialog.wait_for(state="hidden")
        assert not negative_zero()
        page.click("#undo")
        assert negative_zero()
        expand()
        pencil.click()
        value.fill("[]")
        apply.click()
        dialog.wait_for(state="hidden")
        assert inner(page.evaluate("project"))[identifier]["op"]["constant"] == []
        if lang == "ja":
            run([0] * 5)
        page.click("#undo")
        run([6, 6])

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en loop numeric arrays, invalid JSON, signed zero, IME, undo, sum and reload")
