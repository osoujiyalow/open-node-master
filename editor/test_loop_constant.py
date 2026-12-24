"""Edit numeric literals in expanded top-level loop bodies without opening a frame."""
from copy import deepcopy
import json
from pathlib import Path
import shutil

from playwright.sync_api import sync_playwright

html = Path(__file__).resolve().parents[1] / "target/ONM-Phase11CL.html"


def u64(value):
    return {"dtype": "u64", "value": str(value)}


def fixture(kind="for", typed=False):
    ref = {"id": "step", "version": 1}
    op = {"for_loop": {"body": ref}} if kind == "for" else {
        "while_loop": {"body": ref, "max_iterations": 3}}
    inputs = ["count", "seed"] if kind == "for" else ["seed"]
    nodes = [
        {"id": "count", "op": {"constant": 3}},
        {"id": "seed", "op": {"constant": u64(0) if typed else 0}},
        {"id": "loop", "op": op, "inputs": inputs},
        {"id": "out", "op": "display", "inputs": ["loop"]},
    ]
    body = [
        {"id": "state", "op": {"param": {"index": 0, "ty": {"scalar": "u64"} if typed else "number"}}},
        {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
        {"id": "amount", "op": {"constant": u64(9007199254740993) if typed else 2}},
        {"id": "again", "op": {"constant": True}},
    ]
    if not typed:
        body.append({"id": "next", "op": "add", "inputs": ["state", "amount"]})
    definition = {**ref, "output": "amount" if typed else "next", "graph": {"nodes": body}}
    if kind == "while":
        definition["stop"] = "again"
    return {"schema_version": 2, "layout": {}, "graph": {"nodes": nodes}, "subgraphs": [definition]}


def literal(doc):
    nodes = doc["subgraphs"][0]["graph"]["nodes"]
    return next(n["op"]["constant"] for n in nodes if n["id"] == "amount")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes [data-id="loop"]')
    button = card.locator('.loopConstantEdit[data-body-id="amount"]')
    dialog = page.locator("#loopConstantDialog")
    value = page.locator("#loopConstantValue")
    apply = page.locator("#loopConstantApply")
    cancel = page.locator("#loopConstantCancel")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def load(doc):
        page.evaluate("doc => load(doc, 'constant-test')", doc)

    def expand(editable=True):
        toggle = card.locator(".loopExpand")
        if toggle.get_attribute("aria-expanded") == "false":
            assert not button.is_visible()
            toggle.click()
        card.locator('.loopBodyNode[data-body-id="amount"]').wait_for()
        assert card.locator(".loopConstantEdit").count() == 2 * int(editable)
        assert card.locator('.loopConstantEdit[data-body-id="again"]').is_visible() == editable
        assert button.is_visible() == editable

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    def save_reload(name, expected, output):
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert literal(json.loads(data)) == expected
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        assert literal(page.evaluate("project")) == expected
        run(output)

    for lang, kind, factor in [("ja", "for", 3), ("en", "while", 1)]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        load(fixture(kind))
        expand()
        run(2 * factor)
        before = snapshot()
        original = page.evaluate("project")
        page.dispatch_event("#search", "compositionstart")
        button.evaluate("b => b.click()")
        assert not dialog.is_visible()
        page.dispatch_event("#search", "compositionend")
        button.click()
        dialog.wait_for()
        assert value.input_value() == "2"
        assert button.get_attribute("title").endswith("amount · f64")
        assert page.inner_text("#loopConstantTitle") == (
            "ループ内の定数を編集" if lang == "ja" else "Edit loop constant")
        value.fill("4")
        value.dispatch_event("compositionstart")
        apply.evaluate("b => b.click()")
        assert dialog.is_visible() and snapshot() == before
        value.dispatch_event("compositionend")
        cancel.click()
        dialog.wait_for(state="detached")
        assert snapshot() == before
        button.click()
        assert value.input_value() == "2"
        apply.click()
        dialog.wait_for(state="detached")
        assert snapshot() == before

        button.click()
        value.fill("4")
        apply.click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("[!!scope, undo.length, dirty]") == [False, 1, True]
        assert literal(page.evaluate("project")) == 4
        run(4 * factor)
        page.click("#undo")
        assert page.evaluate("project") == original
        run(2 * factor)
        page.click("#redo")
        save_reload("constant-" + lang, 4, 4 * factor)

    load(fixture(typed=True))
    expand()
    before = snapshot()
    button.click()
    assert value.input_value() == "9007199254740993"
    for invalid in ("18446744073709551616", "-1", "2.5"):
        value.fill(invalid)
        apply.click()
        assert dialog.is_visible() and snapshot() == before
        assert value.get_attribute("aria-invalid") == "true"
        assert page.inner_text("#loopConstantError").strip()
    maximum = u64(2**64 - 1)
    value.fill(maximum["value"])
    apply.click()
    dialog.wait_for(state="hidden")
    assert literal(page.evaluate("project")) == maximum
    save_reload("exact-u64", maximum, maximum)

    shared = fixture()
    other = deepcopy(shared["graph"]["nodes"][2])
    other["id"] = "other"
    shared["graph"]["nodes"].append(other)
    load(shared)
    expand(False)

    nested = fixture()
    inner = nested["graph"]["nodes"]
    nested["subgraphs"].append({"id": "wrapper", "version": 1, "output": "loop",
                                "graph": {"nodes": inner[:-1]}})
    nested["graph"]["nodes"] = [
        {"id": "invoke", "op": {"call": {"id": "wrapper", "version": 1}}},
        {"id": "out", "op": "display", "inputs": ["invoke"]},
    ]
    load(nested)
    page.dblclick('#nodes [data-id="invoke"]')
    assert page.evaluate("current().id") == "wrapper"
    expand(False)
    assert not errors, errors
    browser.close()
    print("OK: inline For/While numeric editing, IME, undo, exact u64 and scope limits")
