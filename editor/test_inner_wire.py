"""Connect two children of an expanded For or While without entering its body."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(kind="for"):
    ref = {"id": "step", "version": 1}
    op = {"for_loop": {"body": ref}} if kind == "for" else {
        "while_loop": {"body": ref, "max_iterations": 3}}
    parent = [
        {"id": "count", "op": {"constant": 3}},
        # A parent and a child may share an ID. Only the local operand is wanted.
        {"id": "amount", "op": {"constant": 3}},
        {"id": "loop", "op": op, "inputs": ["count", "amount"] if kind == "for" else ["amount"]},
        {"id": "out", "op": "display", "inputs": ["loop"]},
    ]
    inner = [
        {"id": "state", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
        {"id": "amount", "op": {"constant": 2}},
        {"id": "next", "op": "add", "inputs": ["state"]},
    ]
    body = {**ref, "output": "next", "graph": {"nodes": inner}}
    if kind == "while":
        inner[-1].update(op="subtract", inputs=["", "state"])
        inner.append({"id": "done", "op": {"constant": True}})
        body["stop"] = "done"
    return {"schema_version": 2, "layout": {}, "graph": {"nodes": parent}, "subgraphs": [body]}


def nodes(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


def verify(doc, original, index):
    assert nodes(doc)["loop"]["inputs"] == nodes(original)["loop"]["inputs"]
    inner = nodes(doc["subgraphs"][0])
    assert inner.keys() == nodes(original["subgraphs"][0]).keys()
    assert inner["amount"]["op"] == {"constant": 2}
    assert inner["next"]["inputs"] == (["state", "amount"] if index else ["amount", "state"])


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes [data-id="loop"]')
    inputs = loop.locator(".innerInput")
    edit = loop.locator('.loopBodyNode[data-body-id="next"]')

    def source(name="amount"):
        return loop.locator(f'.innerOutput[data-body-id="{name}"]')

    def target(index):
        return loop.locator(f'.innerInput[data-body-id="next"][data-index="{index}"]')

    def load(doc):
        page.evaluate("doc => load(doc, '枠内配線')", doc)
        loop.locator(".loopExpand").click()
        assert not inputs.count()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    for lang, kind, index, expected in [("ja", "for", 1, 9), ("en", "while", 0, -1)]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        load(fixture(kind))
        original = page.evaluate("project")
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        source().click()
        assert not inputs.count() and snapshot() == before
        page.dispatch_event("#search", "compositionend")

        for cancel in ("repeat", "escape"):
            source().click()
            assert target(index).is_visible() and not target(1 - index).count()
            assert not loop.locator(".loopTarget").count()
            if cancel == "repeat":
                source().click()
            else:
                page.keyboard.press("Escape")
            assert not inputs.count() and snapshot() == before

        source().click()
        page.dispatch_event("#search", "compositionstart")
        target(index).click()
        assert snapshot() == before
        page.dispatch_event("#search", "compositionend")
        if not target(index).is_visible():
            source().click()
        target(index).click()
        assert not inputs.count()
        assert page.evaluate("[scope, wire, undo.length, redo.length]") == [0, None, 1, 0]
        assert page.evaluate("expandedLoop === node('loop')")
        assert loop.locator('svg path[data-source="amount"][data-target="next"]').count() == 1
        after = page.evaluate("project")
        verify(after, original, index)
        assert after["graph"] == original["graph"]
        run(expected)
        page.click("#undo")
        assert page.evaluate("project") == original
        page.click("#redo")
        assert page.evaluate("project") == after
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        verify(json.loads(data), original, index)
        name = "内部配線-" + kind
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        verify(page.evaluate("project"), original, index)
        run(expected)
        loop.locator(".loopExpand").click()
        edit.click()
        page.wait_for_selector("#frameApply")
        assert page.evaluate("current().id") == "step"
        assert page.evaluate("[...selected]") == ["next"]
        page.click("#frameBack")

    # A comparison produces a Boolean even though both operands are numbers.
    doc = fixture("while")
    body = doc["subgraphs"][0]
    nodes(body)["next"].update(op="add", inputs=["state", "amount"])
    nodes(body)["done"].update(op="bool_not", inputs=[])
    body["graph"]["nodes"].append({"id": "less", "op": "greater", "inputs": ["i", "amount"]})
    load(doc)
    source("less").click()
    loop.locator('.innerInput[data-body-id="done"][data-index="0"]').click()
    run(5)

    # Exercise each supported operand, including array/number pairs in both orders.
    page.evaluate("""doc => {
        const cases = [
            ...["add","subtract","multiply","divide","greater"].map(op => [op, 4, 2]),
            ...["negate","absolute","reciprocal"].map(op => [op, 4]),
            ...["bool_and","bool_or","bool_xor"].map(op => [op, true, false]),
            ["bool_not", true], ["concat", "測定", "中"], ["length", "測定"],
            ["byte_length", "測定"], ["size", [4, 5]], ["sum", [4, 5]],
            ["index", [4, 5], 1], ["append", [4, 5], 1]
        ];
        const list = doc.subgraphs[0].graph.nodes;
        const amount = list.find(n => n.id === "amount");
        const next = list.find(n => n.id === "next");
        next.inputs = [];
        for (const [op, ...values] of cases) {
            next.op = op;
            for (const [index, value] of values.entries()) {
                amount.op.constant = value;
                load(doc, op);
                const owner = node("loop"), body = frameTarget(owner, 0);
                expandedLoop = owner;
                const inner = id => body.graph.nodes.find(n => n.id === id);
                connectInnerWire(owner, body, inner("amount"), inner("next"), index);
                const expected = index === 0 ? ["amount"] : ["", "amount"];
                if (str(inner("next").inputs) !== str(expected) || undo.length !== 1)
                    throw Error(op + " #" + index);
            }
        }
    }""", fixture())

    # A failed gesture must never attach a wire or consume an undo slot.
    for reason in ("wrong-type", "shared", "self", "downstream", "order", "occupied"):
        doc = fixture()
        body = doc["subgraphs"][0]
        children = body["graph"]["nodes"]
        start = "amount"
        if reason == "wrong-type":
            nodes(body)["amount"]["op"]["constant"] = True
        elif reason == "shared":
            doc["graph"]["nodes"].append({**deepcopy(nodes(doc)["loop"]), "id": "also"})
        elif reason == "self":
            start = "next"
        elif reason == "downstream":
            children.append({"id": "later", "op": "add", "inputs": ["next", "i"]})
            start = "later"
        elif reason == "order":
            nodes(body)["amount"]["after"] = ["next"]
        else:
            nodes(body)["next"]["inputs"].append("i")
        load(doc)
        before = snapshot()
        if source(start).is_visible() and source(start).is_enabled():
            source(start).click()
            assert not target(0).count()
            if reason == "occupied":
                assert not target(1).count()
            elif target(1).is_visible() and target(1).is_enabled():
                target(1).click()
        assert snapshot() == before, reason

    assert not errors, errors
    browser.close()
    print("OK: inner For/While wiring in both languages, IME, cycles, undo, save and reload")
