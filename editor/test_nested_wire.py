"""Edit the inner diagram of a loop in a privately called subgraph."""
from copy import deepcopy
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def call(name, target):
    return {"id": name, "op": {"call": {"id": target, "version": 1}}}


def wrapped(example, kind):
    doc = deepcopy(example)
    parent = [n for n in doc["graph"]["nodes"] if n["id"] in ("seed", "count", "loop")]
    if kind == "while":
        loop = next(n for n in parent if n["id"] == "loop")
        loop["op"] = {"while_loop": {"body": loop["op"]["for_loop"]["body"], "max_iterations": 5}}
        loop["inputs"] = ["seed"]
    # An identically named constant in the parent must not be deleted or wired.
    parent.append({"id": "one", "op": {"constant": 99}})
    doc["subgraphs"][0]["graph"]["nodes"].append({"id": "finish", "op": {"constant": True}})
    doc["subgraphs"].extend([
        {"id": "wrapper", "version": 1, "output": "loop", "graph": {"nodes": parent}},
        {"id": "外側", "version": 1, "output": "invoke", "graph": {"nodes": [call("invoke", "wrapper")]}},
    ])
    doc["graph"]["nodes"] = [call("outer", "外側"), {"id": "out", "op": "display", "inputs": ["outer"]}]
    return doc


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    example = page.evaluate("examples.early_exit")
    loop = page.locator('#nodes [data-id="loop"]')

    def child(identifier):
        return loop.locator(f'.loopBodyNode[data-body-id="{identifier}"]')

    def source(identifier):
        return loop.locator(f'.innerOutput[data-body-id="{identifier}"]')

    def inner():
        return {n["id"]: n for n in page.evaluate("project.subgraphs[0].graph.nodes")}

    def enter(doc):
        page.evaluate("doc => load(doc, '子グラフの配線')", doc)
        page.dblclick('#nodes [data-id="outer"]')
        page.dblclick('#nodes [data-id="invoke"]')
        assert page.evaluate("current().id") == "wrapper"
        loop.locator(".loopExpand").click()
        child("next").wait_for()

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    for lang, kind in [("ja", "for"), ("en", "while")]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        doc = wrapped(example, kind)
        enter(doc)
        original = page.evaluate("project")
        run(5)
        old = inner()
        loop.locator(".loopAddNode").click()
        page.select_option("#innerAddKind", value="constant")
        page.click("#innerAddApply")
        page.wait_for_selector("#innerAddDialog", state="hidden")
        added, = inner().keys() - old.keys()
        assert inner()[added]["op"] == {"constant": 0}
        loop.locator(f'.loopConstantEdit[data-body-id="{added}"]').click()
        page.fill("#loopConstantValue", "2")
        page.click("#loopConstantApply")

        child("next").click(button="right")
        page.click('#innerWireDialog [data-index="1"]')
        assert inner()["next"]["inputs"] == ["state"]
        source(added).click()
        loop.locator('.innerInput[data-body-id="next"][data-index="1"]').click()
        assert inner()["next"]["inputs"] == ["state", added]
        run(6)
        source("finish").click()
        loop.locator('.innerTerminal[data-role="stop"]').click()
        assert page.evaluate("project.subgraphs[0].stop") == "finish"
        run(4)
        source("i").click()
        loop.locator('.innerTerminal[data-role="output"]').click()
        assert page.evaluate("project.subgraphs[0].output") == "i"
        run(0)
        child("one").click(button="right")
        page.click("#innerRemoveApply")
        page.wait_for_selector("#innerRemoveDialog", state="hidden")
        assert "one" not in inner()
        assert page.evaluate("[current().id, undo.length]") == ["wrapper", 7]
        edited = page.evaluate("project")
        assert edited["graph"] == original["graph"]
        assert edited["subgraphs"][1:] == original["subgraphs"][1:]
        run(0)
        for _ in range(7):
            page.click("#undo")
        assert page.evaluate("project") == original
        run(5)
        for _ in range(7):
            page.click("#redo")
        assert page.evaluate("project") == edited
        run(0)

        doc["graph"]["nodes"].append(call("other", "外側"))
        enter(doc)
        before = page.evaluate("str([project, undo, redo, dirty])")
        assert not loop.locator(".loopAddNode,.innerOutput,.innerInput,.innerTerminal,.loopConstantEdit").count()
        loop.locator(".loopDiagram").evaluate("""view => {
            const dataTransfer = new DataTransfer();
            dataTransfer.setData("application/onm", "constant");
            view.dispatchEvent(new DragEvent("drop", {bubbles:true, cancelable:true, dataTransfer}));
        }""")
        assert page.evaluate("current().id") == "wrapper"
        assert page.evaluate("str([project, undo, redo, dirty])") == before
        # A parent-to-body connection would also change the shared signature.
        assert page.evaluate("""() => {
            try { addFixedLoopInput(node('loop'), 'one'); }
            catch (e) { return true; }
            return false;
        }""")
        child("next").click(button="right")
        assert not page.locator("#innerWireDialog, #innerRemoveDialog").count()
        assert page.evaluate("str([project, undo, redo, dirty])") == before

    assert not errors, errors
    browser.close()
    print("OK: nested For/While inner operations, ownership, undo and execution in both languages")
