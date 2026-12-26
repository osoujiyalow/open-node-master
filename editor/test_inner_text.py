"""Preserve Unicode text in expanded loops and feed its scalar count into the next state."""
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
        page.evaluate("doc => load(doc, '文字列 / Text')", doc)
        expand()
        run([3, 4, 5])
        original = page.evaluate("project")
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value="text_constant")
        labels.add(page.locator("#innerAddKind option:checked").inner_text())
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        added = page.evaluate("project")
        identifier, = inner(added).keys() - inner(original).keys()
        assert inner(added)[identifier]["op"]["constant"] == ""
        assert added["graph"] == original["graph"]
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        pencil = loop.locator(f'.loopConstantEdit[data-body-id="{identifier}"]')
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        pencil.click()
        assert not dialog.is_visible() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        pencil.click()
        assert value.input_value() == ""
        text = "  あ😀か\u3099\nEnglish e\u0301\t "
        value.fill(text)
        value.dispatch_event("compositionstart")
        apply.click()
        assert dialog.is_visible() and snapshot() == before
        value.dispatch_event("compositionend")
        cancel.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        pencil.click()
        assert value.input_value() == ""
        apply.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before

        pencil.click()
        value.fill(text)
        apply.click()
        dialog.wait_for(state="hidden")
        changed = deepcopy(added)
        inner(changed)[identifier]["op"]["constant"] = text
        assert page.evaluate("project") == changed
        assert page.evaluate("[scope, undo.length]") == [0, 2]
        run([3, 4, 5])
        page.click("#undo")
        assert page.evaluate("project") == added
        page.click("#undo")
        assert page.evaluate("project") == original
        page.click("#redo")
        page.click("#redo")
        assert page.evaluate("project") == changed

        expand()
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value="length")
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        length, = inner(page.evaluate("project")).keys() - inner(changed).keys()
        loop.locator(f'.innerOutput[data-body-id="{identifier}"]').click()
        loop.locator(f'.innerInput[data-body-id="{length}"][data-index="0"]').click()
        wired = page.evaluate("project")
        assert inner(wired)[length]["inputs"] == [identifier]
        loop.locator(f'.innerOutput[data-body-id="{length}"]').click()
        output.click()
        connected = deepcopy(wired)
        connected["subgraphs"][0]["output"] = length
        assert page.evaluate("project") == connected
        assert connected["graph"] == original["graph"]
        assert page.evaluate("[scope, undo.length]") == [0, 5]
        # The original stop comparison still sees seed + 1, then length + 1.
        run([len(text), len(text)])
        page.click("#undo")
        assert page.evaluate("project") == wired
        run([3, 4, 5])
        page.click("#redo")
        assert page.evaluate("project") == connected

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        serialized = json.loads(data.decode("utf-8"))
        assert serialized["subgraphs"][0]["output"] == length
        assert inner(serialized)[identifier]["op"]["constant"] == text
        name = "文字列-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        run([len(text), len(text)])
        expand()
        pencil.click()
        assert value.input_value() == text
        value.fill("")
        apply.click()
        dialog.wait_for(state="hidden")
        assert inner(page.evaluate("project"))[identifier]["op"]["constant"] == ""
        if lang == "ja":
            run([0] * 5)
        page.click("#undo")
        run([len(text), len(text)])

        mixed = deepcopy(added)
        raw = "あ\r\nB\rC"
        inner(mixed)[identifier]["op"]["constant"] = raw
        page.evaluate("doc => load(doc, 'mixed')", mixed)
        expand()
        pencil.click()
        assert json.loads(value.input_value()) == raw
        before = snapshot()
        apply.click()
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        pencil.click()
        for invalid in ["true", '"invalid', r'"\ud800"']:
            value.fill(invalid)
            apply.click()
            assert dialog.is_visible() and snapshot() == before
        value.fill(json.dumps(raw + "D", ensure_ascii=False))
        apply.click()
        dialog.wait_for(state="hidden")
        assert inner(page.evaluate("project"))[identifier]["op"]["constant"] == raw + "D"

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en loop text constants, Unicode, IME, undo, scalar count and reload")
