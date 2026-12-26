"""Configure conditional collection through the parent For loop context menu."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def verify_added(original, doc, owner, config):
    before = {n["id"]: n for n in original["graph"]["nodes"]}
    main = {n["id"]: n for n in doc["graph"]["nodes"]}
    assert len(main) == len(before) + 2
    for key, old in before.items():
        assert main[key]["op"] == old["op"]
        assert main[key].get("inputs", []) == old.get("inputs", [])
    added = [main[k] for k in main.keys() - before.keys()]
    collect, = [n for n in added if n["op"] == {"collect": config}]
    display, = [n for n in added if n["op"] == "display"]
    assert collect["inputs"] == [owner]
    assert display["inputs"] == [collect["id"]]
    return display["id"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#collectionDialog")

    def run(expected):
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def open_dialog(owner, pin):
        target = ".pin.out" if pin else ".nodeTitle"
        page.click(f'#nodes [data-id="{owner}"] {target}', button="right")
        page.click('#menu [data-action="collect-values"]')
        dialog.wait_for(state="visible")
        assert page.input_value("#collectionValue") == "next"
        assert page.input_value("#collectionAccept") == ""

    def choose(value, accept):
        page.select_option("#collectionValue", value=value)
        page.select_option("#collectionAccept", value=accept)

    def apply():
        page.click("#collectionApply")
        dialog.wait_for(state="hidden")

    def options(selector):
        return set(page.locator(selector + " option").evaluate_all(
            "items => items.map(item => item.value).filter(Boolean)"
        ))

    def check_cancel_and_ime():
        before = snapshot()
        open_dialog("loop", False)
        page.click("#collectionApply")
        assert dialog.is_visible()
        assert page.inner_text("#collectionError").strip()
        assert snapshot() == before
        choose("next", "done")
        assert page.is_visible("#collectionDisclosure")
        page.dispatch_event("#collectionAccept", "compositionstart")
        page.click("#collectionApply")
        assert dialog.is_visible()
        assert snapshot() == before
        page.dispatch_event("#collectionAccept", "compositionend")
        page.click("#collectionCancel")
        dialog.wait_for(state="hidden")
        assert snapshot() == before

    def check_reuse():
        page.select_option("#example", label="collect")
        expected = {"accepted": [4, 5], "positions": [1, 2], "history": [3, 4, 5]}
        run(expected)
        before = snapshot()
        for value, display, pin in [("next", "accepted", False), ("i", "positions", True)]:
            open_dialog("loop", pin)
            choose(value, "keep")
            apply()
            assert page.evaluate("[...selected]") == [display]
            assert snapshot() == before

        # Publishing a private numeric value and condition appends both IDs
        # after the existing ports. On the stop iteration, prior state is 4.
        original = page.evaluate("project")
        open_dialog("loop", False)
        choose("state", "done")
        notice = page.inner_text("#collectionDisclosure")
        assert "state" in notice and "done" in notice
        apply()
        added = page.evaluate("project")
        display = verify_added(original, added, "loop", {"value": "state", "accept": "done"})
        assert added["subgraphs"][0]["exports"] == ["i", "keep", "state", "done"]
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        run({**expected, display: [4]})
        page.click("#undo")
        assert page.evaluate("project") == original
        run(expected)

        # Preserve a pre-existing collector that has lost only its display.
        page.evaluate("""doc => {
            doc.graph.nodes = doc.graph.nodes.filter(n => n.id !== "accepted");
            load(doc, "未表示の収集");
        }""", original)
        missing = page.evaluate("project")
        open_dialog("loop", True)
        choose("next", "keep")
        apply()
        restored = page.evaluate("project")
        base = {n["id"]: n for n in missing["graph"]["nodes"]}
        current = {n["id"]: n for n in restored["graph"]["nodes"]}
        assert restored["subgraphs"] == missing["subgraphs"]
        assert all(current[k] == v for k, v in base.items())
        display, = current.keys() - base.keys()
        assert current[display]["op"] == "display"
        assert current[display]["inputs"] == ["selected"]
        run({"positions": [1, 2], "history": [3, 4, 5], display: [4, 5]})
        page.click("#undo")
        assert page.evaluate("project") == missing

        # The operation name alone cannot establish the type of a draft node.
        page.evaluate("""doc => {
            doc.subgraphs[0].graph.nodes.push(
                {id:"unwired", op:"divide", inputs:[]},
                {id:"bad_compare", op:"greater", inputs:["keep", "one"]}
            );
            load(doc, "未配線と型不一致");
        }""", original)
        before = snapshot()
        open_dialog("loop", False)
        assert "unwired" not in options("#collectionValue")
        assert "bad_compare" not in options("#collectionAccept")
        assert "bad_compare" not in options("#collectionValue")
        assert "state" in options("#collectionValue")
        assert "done" in options("#collectionAccept")
        page.click("#collectionCancel")
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        page.evaluate("doc => load(doc, '収集')", original)

        # A second caller can use public outputs, but must not change the
        # common body's interface. Its loop deliberately runs all five steps.
        page.evaluate("""() => {
            const doc = clone(project);
            const other = clone(node('loop'));
            other.id = 'other';
            other.op.for_loop.early_exit = false;
            doc.graph.nodes.push(other);
            load(doc, '共有本体');
        }""")
        shared = page.evaluate("project")
        before = snapshot()
        for value, accept in [("next", "done"), ("state", "keep")]:
            assert page.evaluate("""([value, accept]) => {
                try { showCollection(node('other'), value, accept); }
                catch (error) { return error.constructor === Error && !!error.message; }
                return false;
            }""", [value, accept])
            assert snapshot() == before
        open_dialog("other", True)
        assert options("#collectionValue") == {"next", "i", "keep"}
        assert options("#collectionAccept") == {"keep"}
        choose("i", "keep")
        apply()
        added = page.evaluate("project")
        assert added["subgraphs"] == shared["subgraphs"]
        display = verify_added(shared, added, "other", {"value": "i", "accept": "keep"})
        run({**expected, display: [1, 2, 3, 4]})
        page.click("#undo")
        assert page.evaluate("project") == shared

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="early_exit")
        original = page.evaluate("project")
        existing = {"final": 5, "completed": 3, "history": [3, 4, 5]}
        run(existing)
        check_cancel_and_ime()
        open_dialog("loop", language == "en")
        choose("next", "done")
        apply()
        added = page.evaluate("project")
        display = verify_added(original, added, "loop", {"accept": "done"})
        assert added["subgraphs"][0]["exports"] == ["done"]
        assert added["subgraphs"][0]["stop"] == "done"
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        expected = {**existing, display: [5]}
        run(expected)
        page.click("#undo")
        assert page.evaluate("project") == original
        run(existing)
        page.click("#redo")
        assert page.evaluate("project") == added
        run(expected)

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        doc = json.loads(data)
        assert verify_added(original, doc, "loop", {"accept": "done"}) == display
        assert doc["subgraphs"][0]["exports"] == ["done"]
        name = f"条件付き収集-{language}"
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)
        run(expected)
        check_reuse()

    assert not errors, errors
    browser.close()
    print("OK: ja/en collect, export, reuse, shared body, cancel, synthetic IME, undo and reload")
