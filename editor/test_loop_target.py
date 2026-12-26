"""Wire a parent output to a free operand inside a loop in one undoable edit."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(kind="for", operation="add", index=1, ty="number", initial=3, amount=4):
    ref = {"id": "step", "version": 1}
    op = {"for_loop": {"body": ref}} if kind == "for" else {
        "while_loop": {"body": ref, "max_iterations": 3}}
    loop_inputs = ["count", "seed"] if kind == "for" else ["seed"]
    parent = [
        {"id": "count", "op": {"constant": 3}},
        {"id": "seed", "op": {"constant": initial}},
        {"id": "amount", "op": {"constant": amount}},
        {"id": "loop", "op": op, "inputs": loop_inputs},
        {"id": "out", "op": "display", "inputs": ["loop"]},
    ]
    inner = [
        {"id": "state", "op": {"param": {"index": 0, "ty": ty}}},
        {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
        {"id": "next", "op": operation, "inputs": ["state"] if index else ["", "state"]},
    ]
    body = {**ref, "output": "next", "graph": {"nodes": inner}}
    if kind == "while":
        inner.append({"id": "done", "op": {"constant": True}})
        body["stop"] = "done"
    return {"schema_version": 2, "layout": {}, "graph": {"nodes": parent}, "subgraphs": [body]}


def nodes(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


def verify(doc, kind, index, ty="number"):
    parent = nodes(doc)
    expected = ["count", "seed", "amount"] if kind == "for" else ["seed", "amount"]
    assert parent["loop"]["inputs"] == expected
    assert parent["out"]["inputs"] == ["loop"]
    body, = doc["subgraphs"]
    inner = nodes(body)
    assert inner["amount"]["op"]["param"] == {"index": 2, "ty": ty}
    assert inner["next"]["inputs"] == (["state", "amount"] if index else ["amount", "state"])
    assert inner["state"]["op"]["param"]["index"] == 0
    assert inner["i"]["op"]["param"]["index"] == 1
    assert body["output"] == "next"
    if kind == "while":
        assert body["stop"] == "done"


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes [data-id="loop"]')
    targets = loop.locator(".loopTarget")

    def source(name="amount"):
        return page.locator(f'#nodes [data-id="{name}"] .pin.out')

    def target(index):
        return loop.locator(f'.loopTarget[data-body-id="next"][data-index="{index}"]')

    def load(doc):
        page.evaluate("doc => load(doc, '配線 / Wiring')", doc)
        loop.locator(".loopExpand").click()
        assert not targets.count()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        for kind, operation, index, expected in [("for", "add", 1, 15), ("while", "subtract", 0, 1)]:
            load(fixture(kind, operation, index))
            original = page.evaluate("project")
            before = snapshot()
            source().click()
            loop.locator('.loopBodyNode[data-body-id="next"]').click()
            assert page.evaluate("[wire, scope]") == ["amount", 0]
            page.keyboard.press("Escape")
            assert page.evaluate("wire") is None and snapshot() == before
            free = target(index)
            if lang == "ja":
                source().click()
                assert page.evaluate("wire") == "amount"
                assert free.is_visible() and not target(1 - index).count()
                page.dispatch_event("#search", "compositionstart")
                free.click()
                assert snapshot() == before
                assert page.evaluate("wire") == "amount"
                page.dispatch_event("#search", "compositionend")
                free.click()
            else:
                # The target only appears on pointerdown, so use the real drag sequence.
                source().drag_to(free)
            assert page.evaluate("[wire, scope, undo.length, redo.length]") == [None, 0, 1, 0]
            after = page.evaluate("project")
            verify(after, kind, index)
            assert not targets.count()
            run(expected)
            page.click("#undo")
            assert page.evaluate("project") == original
            page.click("#redo")
            assert page.evaluate("project") == after
            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            verify(json.loads(data), kind, index)
            name = f"枠内配線-{lang}-{kind}"
            page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                           "buffer": data})
            page.wait_for_function("n => !job && name === n", arg=name)
            verify(page.evaluate("project"), kind, index)
            run(expected)

    # A refusal can hide a pin or reject the connection when it is attempted.
    for reason in ("type", "shared", "self", "downstream", "after", "duplicate", "occupied"):
        doc = fixture()
        parent = doc["graph"]["nodes"]
        start = "amount"
        if reason == "type":
            nodes(doc)["amount"]["op"]["constant"] = True
        elif reason == "shared":
            parent.append({**deepcopy(nodes(doc)["loop"]), "id": "also"})
        elif reason == "self":
            start = "loop"
        elif reason == "downstream":
            parent.append({"id": "later", "op": "add", "inputs": ["loop", "seed"]})
            start = "later"
        elif reason == "after":
            nodes(doc)["amount"]["after"] = ["loop"]
        elif reason == "duplicate":
            start = "seed"
        else:
            nodes(doc["subgraphs"][0])["next"]["inputs"].append("i")
        load(doc)
        before = snapshot()
        source(start).click()
        assert page.evaluate("wire") == start
        assert not target(0).count()
        if reason == "occupied":
            assert not targets.count()
        elif target(1).is_visible() and target(1).is_enabled():
            target(1).click()
        assert snapshot() == before, reason
        page.keyboard.press("Escape")

    for operation, ty, seed, value, expected in [
        ("multiply", "number", 3, 2, 24), ("divide", "number", 8, 2, 1),
        ("bool_and", "bool", True, False, False), ("bool_or", "bool", False, True, True),
        ("concat", "text", "測定", "中", "測定中中中"),
    ]:
        load(fixture("for", operation, 1, ty, seed, value))
        source().click()
        target(1).click()
        verify(page.evaluate("project"), "for", 1, ty)
        run(expected)

    # A greater-than predicate can be the stop condition, independent of the state type.
    doc = fixture("while", initial=3, amount=4)
    inner = doc["subgraphs"][0]
    nodes(inner)["next"]["inputs"].append("one")
    inner["graph"]["nodes"].append({"id": "one", "op": {"constant": 1}})
    nodes(inner)["done"].update(op="greater", inputs=["next"])
    load(doc)
    source().click()
    assert not target(1).count()
    loop.locator('.loopTarget[data-body-id="done"][data-index="1"]').click()
    inner = page.evaluate("project.subgraphs[0]")
    assert nodes(inner)["done"]["inputs"] == ["next", "amount"]
    assert nodes(inner)["next"]["inputs"] == ["state", "one"]
    run(5)

    # An unrelated inner constant already owns the source's ID.
    doc = fixture()
    doc["subgraphs"][0]["graph"]["nodes"].append({"id":"amount","op":{"constant":99}})
    load(doc)
    source().click()
    target(1).click()
    connected = page.evaluate("project")
    inner = nodes(connected["subgraphs"][0])
    arg = inner["next"]["inputs"][1]
    assert arg != "amount" and inner[arg]["op"]["param"]["index"] == 2
    assert inner["amount"]["op"]["constant"] == 99
    loop.locator('.loopBodyNode[data-body-id="next"]').click()
    title = page.locator('#nodes [data-id="next"] .nodeTitle')
    title.hover()
    pos = title.bounding_box()
    page.mouse.down()
    page.mouse.move(pos["x"] + pos["width"]/2 + 28, pos["y"] + pos["height"]/2 + 35, steps=6)
    page.mouse.up()
    page.click("#frameBack")
    moved = page.evaluate("project")
    assert moved["layout"] != connected["layout"]
    assert moved["graph"] == connected["graph"]
    assert moved["subgraphs"] == connected["subgraphs"]
    with page.expect_download() as saved:
        page.click("#save")
    serialized = json.loads(saved.value.path().read_bytes())
    assert nodes(serialized)["loop"]["inputs"] == ["count","seed","amount"]
    assert nodes(serialized["subgraphs"][0])["next"]["inputs"] == ["state",arg]
    run(15)

    assert not errors, errors
    browser.close()
    print("OK: bilingual loop wiring, free operands, cycles, IME, data types, undo and reload")
