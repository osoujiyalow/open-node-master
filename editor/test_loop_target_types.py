"""Wire typed operands in an expanded loop without replacing existing inputs."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(op, result_type, sources, inputs=(), kind="for"):
    ref = {"id": "step", "version": 1}
    loop = {"for_loop": {"body": ref}} if kind == "for" else {
        "while_loop": {"body": ref, "max_iterations": 1}}
    seed = {"bool": False, "number": 0, "array": [1]}[result_type]
    parent = [
        {"id": "count", "op": {"constant": 3}},
        {"id": "seed", "op": {"constant": seed}},
        *({"id": name, "op": {"constant": value}} for name, value in sources.items()),
        {"id": "loop", "op": loop, "inputs": ["count", "seed"] if kind == "for" else ["seed"]},
        {"id": "out", "op": "display", "inputs": ["loop"]},
    ]
    inner = [
        {"id": "state", "op": {"param": {"index": 0, "ty": result_type}}},
        {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
        {"id": "next", "op": op, "inputs": list(inputs)},
    ]
    body = {**ref, "output": "next", "graph": {"nodes": inner}}
    if kind == "while":
        inner.append({"id": "done", "op": {"constant": True}})
        body["stop"] = "done"
    return {"schema_version": 2, "layout": {}, "graph": {"nodes": parent}, "subgraphs": [body]}


def inspect(doc, operands, params):
    parent = {n["id"]: n for n in doc["graph"]["nodes"]}
    body, = doc["subgraphs"]
    inner = {n["id"]: n for n in body["graph"]["nodes"]}
    lead = ["seed"] if "while_loop" in parent["loop"]["op"] else ["count", "seed"]
    assert parent["loop"]["inputs"] == lead + [name for name, _ in params]
    assert inner["next"]["inputs"] == operands
    for i, (name, ty) in enumerate(params, 2):
        assert inner[name]["op"]["param"] == {"index": i, "ty": ty}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes [data-id="loop"]')
    targets = loop.locator('.loopTarget[data-body-id="next"]')

    def pin(index):
        return loop.locator(f'.loopTarget[data-body-id="next"][data-index="{index}"]')

    def arm(name):
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()
        page.click(f'#nodes [data-id="{name}"] .pin.out')
        assert page.evaluate("wire") == name

    def load(doc):
        page.evaluate("doc => load(doc, '親から直接配線')", doc)

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")
        if isinstance(expected, bool):
            assert page.evaluate("typeof result.outputs.out") == "boolean"

    def refuse(name, index):
        before = page.evaluate("str([project,undo,redo,dirty])")
        arm(name)
        if pin(index).is_visible() and pin(index).is_enabled():
            pin(index).click()
        assert page.evaluate("str([project,undo,redo,dirty])") == before
        page.keyboard.press("Escape")
        assert page.evaluate("wire") is None

    for op, ty, value, expected in [
        ("bool_not", "bool", True, False), ("negate", "number", 3, -3),
        ("absolute", "number", -7, 7), ("reciprocal", "number", 4, 0.25),
        ("length", "text", "測定A", 3), ("byte_length", "text", "測定A", 7),
        ("size", "array", [2, 5, 9], 3), ("sum", "array", [2, 5, 9], 16),
    ]:
        output = "bool" if op == "bool_not" else "number"
        load(fixture(op, output, {"arg": value, "bad": 1 if ty != "number" else True}))
        refuse("bad", 0)
        arm("arg")
        assert targets.count() == 1 and pin(0).is_visible() and not pin(1).count(), op
        pin(0).click()
        assert page.evaluate("[wire, scope, undo.length]") == [None, 0, 1]
        inspect(page.evaluate("project"), ["arg"], [("arg", ty)])
        run(expected)

    load(fixture("bool_xor", "bool", {"flag": True}, ["state"]))
    arm("flag")
    assert not pin(0).count()
    pin(1).click()
    inspect(page.evaluate("project"), ["state", "flag"], [("flag", "bool")])
    run(True)

    # A matching second operand cannot repair a wrong type on the first pin.
    load(fixture("append", "number", {"number": 1}, ["state"]))
    refuse("number", 1)

    # Supply the two pins in opposite orders. Parameters follow wiring order,
    # while Index and Append always receive the array first.
    for op, kind, first, expected in [
        ("index", "for", 1, 19), ("append", "while", 0, [7, 19, 1])
    ]:
        if kind == "while":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == ("ja" if kind == "for" else "en")
        load(fixture(op, "number" if op == "index" else "array",
                     {"values": [7, 19], "number": 1}, kind=kind))
        refuse("number", 0)
        refuse("values", 1)
        sources = [("values", "array"), ("number", "number")]
        params = [sources[first], sources[1 - first]]
        arm(params[0][0])
        pin(first).click()
        partial = page.evaluate("project")
        inspect(partial, ["", "number"] if first else ["values"], params[:1])
        arm(params[1][0])
        assert not pin(first).count()
        pin(1 - first).click()
        assert page.evaluate("[wire, scope, undo.length]") == [None, 0, 2]
        complete = page.evaluate("project")
        inspect(complete, ["values", "number"], params)
        run(expected)
        page.click("#undo")
        assert page.evaluate("project") == partial
        page.click("#redo")
        assert page.evaluate("project") == complete
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        inspect(json.loads(data), ["values", "number"], params)
        name = "配列-" + op
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        inspect(page.evaluate("project"), ["values", "number"], params)
        run(expected)

    assert not errors, errors
    browser.close()
    print("OK: unary and XOR loop targets, array vs number pins, reverse order, undo and reload")
