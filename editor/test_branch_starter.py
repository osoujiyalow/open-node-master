"""Build runnable Boolean and text branches from the palette on an empty main graph."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def check_starter(doc, kind, previous):
    nodes = doc["graph"]["nodes"]
    defs = doc["subgraphs"]
    old_nodes = previous["graph"]["nodes"]
    old_defs = previous["subgraphs"]
    assert len({n["id"] for n in nodes}) == len(nodes) == len(old_nodes) + 3
    assert len({d["id"] for d in defs}) == len(defs) == len(old_defs) + 2
    assert all(n in nodes for n in old_nodes) and all(d in defs for d in old_defs)
    added = [n for n in nodes if n not in old_nodes]
    source, = (n for n in added if "constant" in n["op"])
    branch, = (n for n in added if kind in n["op"])
    display, = (n for n in added if n["op"] == "display")
    assert branch["inputs"] == [source["id"]]
    assert display["inputs"] == [branch["id"]]
    operation = branch["op"][kind]
    if kind == "branch":
        assert source["op"]["constant"] is True
        targets = [operation["when_true"], operation["when_false"]]
    else:
        assert source["op"]["constant"] == "測定開始"
        arms = operation["arms"]
        assert arms["測定開始"] == arms["Start"]
        assert arms["停止"] == arms["Stop"] == operation["default"]
        targets = [arms["Start"], arms["Stop"]]
    assert {(r["id"], r["version"]) for r in targets} == {
        (d["id"], d["version"]) for d in defs if d not in old_defs
    }
    return source["id"], display["id"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        outputs = page.evaluate("result?.outputs")
        assert outputs == expected, page.inner_text("#report")
        assert all(type(v) is int for v in outputs.values() if not isinstance(v, list))

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        for kind, ja, en in [("branch", "真偽分岐", "Boolean branch"),
                              ("text_branch", "文字列分岐", "Text branch")]:
            page.select_option("#example", index=1)
            empty = page.evaluate("project")
            assert not empty["graph"]["nodes"] and not empty["subgraphs"]
            title = ja if lang == "ja" else en
            page.fill("#search", title)
            button = page.locator("#palette button").filter(has_text=title)
            assert button.count() == 1
            before = snapshot()
            page.dispatch_event("#search", "compositionstart")
            button.click()
            assert snapshot() == before
            page.dispatch_event("#search", "compositionend")
            button.click()
            page.wait_for_function("nodes().length === 3")
            first = page.evaluate("project")
            source, display = check_starter(first, kind, empty)
            assert page.evaluate("[undo.length, redo.length, scope]") == [1, 0, 0]
            run({display: 1})
            page.click("#undo")
            assert page.evaluate("project") == empty
            page.click("#redo")
            assert page.evaluate("project") == first

            # Repeat the same operation so every initially allocated ID is occupied.
            page.fill("#search", title)
            button.drag_to(page.locator("#canvas"), target_position={"x": 400, "y": 450})
            page.wait_for_function("nodes().length === 6")
            second = page.evaluate("project")
            _, other = check_starter(second, kind, first)
            assert page.evaluate("[undo.length, redo.length, scope]") == [2, 0, 0]
            run({display: 1, other: 1})
            page.click("#undo")
            assert page.evaluate("project") == first
            page.click("#redo")
            assert page.evaluate("project") == second

            cases = [(False, 0), (True, 1), (False, 0)] if kind == "branch" else [
                ("停止", 0), ("Start", 1), ("Stop", 0), ("測定開始", 1), ("未登録", 0)
            ]
            for key, value in cases:
                page.evaluate("""([id, value]) => change(() => {
                    node(id).op.constant = value;
                })""", [source, key])
                run({display: value, other: 1})

            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            doc = json.loads(data)
            assert len(doc["subgraphs"]) == 4 and len(doc["graph"]["nodes"]) == 6
            name = f"分岐-{kind}-{lang}"
            page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                           "buffer": data})
            page.wait_for_function("expected => !job && name === expected", arg=name)
            run({display: 0, other: 1})

    page.select_option("#example", label="early_exit")
    page.evaluate("go(1)")
    body = page.evaluate("current()")
    branch_id = page.evaluate("addBranchStarter('text_branch')")
    updated = page.evaluate("current()")
    assert updated["output"] == body["output"] and updated["stop"] == body["stop"]
    assert updated["graph"]["nodes"][:-3] == body["graph"]["nodes"]
    assert updated["graph"]["nodes"][-2]["id"] == branch_id
    with page.expect_download() as saved:
        page.click("#save")
    page.set_input_files("#file", {"name": "nested.onm", "mimeType": "application/json",
                                   "buffer": saved.value.path().read_bytes()})
    page.wait_for_function("!job && name === 'nested'")
    run({"final": 5, "history": [3, 4, 5], "completed": 3})

    page.select_option("#example", index=1)
    # A stale validation result cannot touch the next project.
    assert page.evaluate("""async () => {
        const pending = addBranchStarter("branch");
        load(examples.bilingual, "another");
        const before = str(project);
        try { await pending; } catch { return before === str(project); }
        return false;
    }""")
    page.select_option("#example", index=1)
    assert page.evaluate("""async () => {
        const list = nodes();
        list.push({id:"base",op:{constant:Array(1000000).fill(1234567)}});
        const before = str(project);
        try { await addBranchStarter("branch"); }
        catch(error) { return error.message.includes("LIMIT") && before === str(project); }
        return false;
    }""")
    assert not errors, errors
    browser.close()
    print("OK: ja/en palette branch starters, IME, click, drag, unique IDs, undo and reload")
