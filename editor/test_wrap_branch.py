"""Verify that wrapped cases preserve the two signatures, selection and exact keys."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

example = DEFAULT_HTML.parents[1] / "docs/audit/phase11hv/start.onm"
original = json.loads(example.read_text(encoding="utf-8"))
original["graph"]["nodes"].extend([
    {"id": "flag", "op": {"constant": False}},
    {"id": "after", "op": "greater", "inputs": ["next", "seed"]},
])
route = '["one","next",1]'
points = [{"x": 236, "y": 162}]
original["layout"]["wireRoutes"] = {"main": {route: points}}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(DEFAULT_HTML.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#branchWrapDialog")
    selector = dialog.locator("#branchWrapSelector")
    fallback = dialog.locator("#branchWrapFallback")
    key = dialog.locator("#branchWrapKey")
    apply = dialog.locator("#branchWrapApply")

    def run(value):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": value}, page.inner_text("#report")

    def load(doc):
        page.evaluate("doc => {load(doc, 'case'); selected = new Set(['next']); render();}", doc)

    def state():
        return page.evaluate("str([project, [...selected], undo, redo, dirty])")

    def show(condition="flag", other="one"):
        page.evaluate("openBranchWrap()")
        expect(dialog).to_be_visible()
        selector.select_option(value=condition)
        fallback.select_option(value=other)

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        load(original)
        page.evaluate("lockedSwitches.add(node('flag'))")
        before = state()
        page.locator('#nodes .node[data-id="next"] .nodeTitle').click(button="right")
        page.locator('#menu [data-action="wrap-branch"]').click()
        expect(selector.locator("option")).to_have_count(2)  # prompt and flag, never downstream after
        expect(fallback.locator("option")).to_have_count(3)
        apply.click()
        expect(dialog.locator('[role="alert"]')).not_to_be_empty()
        assert state() == before
        selector.select_option("flag")
        fallback.select_option("one")
        expect(key).to_be_hidden()
        apply.click()
        expect(dialog).to_be_hidden()
        expect(page.locator(".inlineBranch .branchExpand")).to_be_focused()
        assert page.evaluate("node('next').inputs") == ["flag", "seed", "one"]
        assert page.evaluate("lockedSwitches.has(node('flag'))")
        routes = page.evaluate("project.layout.wireRoutes")
        main = page.evaluate("libraryKey(node('next').op.branch.when_true)")
        assert routes == {main: {route: points}}
        assert page.evaluate("defs().map(d => params(d).map(n => n.id))") == [["seed", "one"]] * 2
        run(1)
        page.evaluate("node('flag').op.constant = true")
        run(3)
        page.click("#undo")
        assert page.evaluate("project") == original

    # A failing operation in an unselected branch must never run.
    skip = deepcopy(original)
    skip["graph"]["nodes"][1]["op"]["constant"] = 0
    skip["graph"]["nodes"][2]["op"] = "divide"
    load(skip)
    show(other="seed")
    apply.click()
    expect(dialog).to_be_hidden()
    run(2)

    # The same UTF-8 value can serve as the selector and as an input in both branches.
    for actual, match, expected in [
        ("__proto__", "__proto__", "__proto__!"),
        ("", "", "!"),
        ("か\u3099", "が", "か\u3099"),
        ("停止 ", "停止", "停止 "),
        ("測定\n開始", "測定\n開始", "測定\n開始!"),
    ]:
        doc = deepcopy(original)
        nodes = doc["graph"]["nodes"]
        del nodes[4:]
        nodes[0]["op"]["constant"] = actual
        nodes[1]["op"]["constant"] = "!"
        nodes[2]["op"] = "concat"
        load(doc)
        show("seed", "seed")
        key.fill(match)
        apply.click()
        expect(dialog).to_be_hidden()
        assert page.evaluate("node('next').inputs") == ["seed", "seed", "one"]
        assert page.evaluate("Object.keys(node('next').op.text_branch.arms)") == [match]
        run(expected)

    # Do not normalize CRLF when using a constant as an exact key.
    exact = deepcopy(doc)
    exact["graph"]["nodes"][0]["op"]["constant"] = "測定\r\n開始"
    load(exact)
    show("seed", "seed")
    dialog.locator("#branchWrapLiteral").check()
    expect(key).to_be_disabled()
    apply.click()
    expect(dialog).to_be_hidden()
    run("測定\r\n開始!")

    # An unrelated draft can remain. A broken condition cannot hide behind it.
    draft = deepcopy(original)
    draft["graph"]["nodes"].insert(0, {"id": "unused", "op": "add"})
    load(draft)
    show()
    apply.click()
    expect(dialog).to_be_hidden()
    assert page.evaluate("!!node('unused') && !!node('next').op.branch")
    draft["graph"]["nodes"].append({"id": "wrong", "op": "greater", "inputs": ["flag", "one"]})
    load(draft)
    show("wrong")
    before = state()
    apply.click()
    expect(dialog.locator('[role="alert"]')).not_to_be_empty()
    assert state() == before
    page.keyboard.press("Escape")
    expect(dialog).to_be_hidden()

    # A malformed key or a stale selection must never commit.
    load(doc)
    show("seed", "seed")
    before = state()
    key.evaluate(r"el => el.value = '\uD800'")
    apply.click()
    expect(dialog.locator('[role="alert"]')).to_contain_text("Unicode")
    assert state() == before
    key.fill("停止")
    page.evaluate("selected.clear()")
    before = state()
    apply.click()
    expect(dialog.locator('[role="alert"]')).to_contain_text("changed")
    assert state() == before
    page.keyboard.press("Escape")
    expect(dialog).to_be_hidden()

    # Wrap inside a subgraph while unrelated unfinished work stays in main.
    nested = deepcopy(original)
    child = {"id": "nested", "version": 1, "output": "next",
             "graph": {"nodes": [n for n in nested["graph"]["nodes"] if n["id"] != "out"]}}
    nested["subgraphs"] = [child]
    nested["layout"] = {}
    nested["graph"]["nodes"] = [
        {"id": "call", "op": {"call": {"id": "nested", "version": 1}}},
        {"id": "out", "op": "display", "inputs": ["call"]},
        {"id": "unused", "op": "add"},
    ]
    load(nested)
    page.evaluate("go(1); selected = new Set(['next']); render()")
    show()
    apply.click()
    expect(dialog).to_be_hidden()
    assert page.evaluate("scope === 1 && current().output === 'next' && !!node('next').op.branch")
    page.evaluate("go(0); project.graph.nodes.pop(); render()")
    run(1)

    # Rust validation is asynchronous. A second edit while it runs wins.
    load(original)
    show()
    page.evaluate("""() => {
        const check = encodeProject;
        encodeProject = async draft => {
            encodeProject = check;
            const result = await check(draft);
            node('one').op.constant = 9;
            return result;
        };
    }""")
    apply.click()
    expect(dialog.locator('[role="alert"]')).to_contain_text("changed")
    assert page.evaluate("node('one').op.constant === 9 && !defs().length && !undo.length")
    page.keyboard.press("Escape")
    expect(dialog).to_be_hidden()

    # A broken comparison or a selector downstream cannot be used to guard the result.
    broken = deepcopy(original)
    broken["graph"]["nodes"][4]["op"] = "greater"
    load(broken)
    before = state()
    page.evaluate("openBranchWrap()")
    expect(dialog).to_be_hidden()
    expect(page.locator("#report")).to_contain_text("selector")
    assert state() == before
    assert not errors, errors
    browser.close()
    print("OK: Boolean case, routed wires, skipped divide, shared input, exact keys and rejected drafts")
