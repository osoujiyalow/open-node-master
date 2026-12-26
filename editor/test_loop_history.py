"""Attach or reuse history displays for numeric For loops in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def history_display(doc, owner):
    main = doc["graph"]["nodes"]
    history, = [n for n in main if n["op"] == "history" and n["inputs"] == [owner]]
    display, = [n for n in main if n["op"] == "display" and n["inputs"] == [history["id"]]]
    return history["id"], display["id"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    action = page.locator('#menu [data-action="loop-history"]')

    def run():
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def open_menu(owner, pin):
        target = ".pin.out" if pin else ".nodeTitle"
        page.click(f'#nodes [data-id="{owner}"] {target}', button="right")
        page.wait_for_selector("#menu")

    def select_existing(owner, display, pin):
        before = snapshot()
        open_menu(owner, pin)
        action.click()
        assert page.evaluate("[...selected]") == [display]
        assert page.locator(f'#nodes .selected[data-id="{display}"]').is_visible()
        assert snapshot() == before

    def check_energy():
        page.select_option("#example", label="energy")
        original = page.evaluate("project")
        assert history_display(original, "integral") == ("history", "history_j")
        for pin in (False, True):
            select_existing("integral", "history_j", pin)
        assert run()["history_j"] == [5, 11, 18, 24]

        # An earlier unused history must not hide the already displayed one.
        page.evaluate("""doc => {
            doc.graph.nodes.unshift({id:"extra", op:"history", inputs:["integral"]});
            load(doc, "複数の履歴");
        }""", original)
        select_existing("integral", "history_j", False)

        # Keep the history producer and remove only its display from the fixture.
        page.evaluate("""doc => {
            doc.graph.nodes = doc.graph.nodes.filter(n => n.id !== "history_j");
            load(doc, "既存の履歴");
        }""", original)
        before = page.evaluate("project")
        open_menu("integral", True)
        action.click()
        after = page.evaluate("project")
        assert len(after["graph"]["nodes"]) == len(before["graph"]["nodes"]) + 1
        history, display = history_display(after, "integral")
        assert history == "history"
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        assert run()[display] == [5, 11, 18, 24]
        page.click("#undo")
        assert page.evaluate("project") == before

    def wrap(kind):
        page.select_option("#example", label="wrap_loop")
        first = page.locator('#nodes [data-id="next"]')
        first.click()
        if kind == "while":
            page.click('#nodes [data-id="done"]', modifiers=["Shift"])
        first.click(button="right")
        page.click(f'#menu [data-action="wrap-{kind}"]')
        page.select_option("#loopWrapState", value="initial")
        if kind == "while":
            page.select_option("#loopWrapStop", value="done")
            page.fill("#loopWrapLimit", "3")
        else:
            page.select_option("#loopWrapCount", value="count")
        page.click("#loopWrapApply")
        page.wait_for_selector("#loopWrapDialog", state="hidden")

    captions = set()
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        check_energy()
        wrap("while")
        before = snapshot()
        for pin in (False, True):
            open_menu("next", pin)
            assert not action.count()
            page.keyboard.press("Escape")
        assert snapshot() == before
        assert run() == {"out": 5}

        wrap("for")
        wrapped = page.evaluate("project")
        assert run() == {"out": 5}
        open_menu("next", language == "en")
        captions.add(action.inner_text())
        action.click()
        added = page.evaluate("project")
        history, display = history_display(added, "next")
        assert len(added["graph"]["nodes"]) == len(wrapped["graph"]["nodes"]) + 2
        assert added["subgraphs"] == wrapped["subgraphs"]
        assert page.evaluate("[undo.length, redo.length]") == [2, 0]
        expected = {"out": 5, display: [3, 4, 5]}
        assert run() == expected
        select_existing("next", display, language != "en")
        page.click("#undo")
        assert page.evaluate("project") == wrapped
        assert run() == {"out": 5}
        page.click("#redo")
        assert page.evaluate("project") == added
        assert run() == expected

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert history_display(json.loads(data), "next") == (history, display)
        name = f"反復履歴-{language}"
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)
        select_existing("next", display, True)
        assert run() == expected

        page.click('#nodes [data-id="count"]')
        page.fill("#constantValue", "0")
        page.click("#panel .primary")
        assert run() == {"out": 2, display: []}
        page.click("#undo")
        assert run() == expected

        # Move the same numeric For into a callable body. Its primary result
        # still reaches the main display, but only main has a history action.
        page.evaluate("""doc => {
            const nodes = doc.graph.nodes.filter(n => n.id !== "out");
            doc.subgraphs.push({id:"nested", version:1, output:"next", graph:{nodes}});
            doc.graph.nodes = [
                {id:"invoke", op:{call:{id:"nested", version:1}}},
                {id:"out", op:"display", inputs:["invoke"]}
            ];
            doc.layout = {};
            load(doc, "内部の数値ループ");
        }""", wrapped)
        assert run() == {"out": 5}
        page.dblclick('#nodes [data-id="invoke"]')
        assert page.evaluate("current().id") == "nested"
        assert page.evaluate("typeOf(current(), 'next')") == "number"
        before = snapshot()
        for pin in (False, True):
            open_menu("next", pin)
            assert not action.count()
            page.keyboard.press("Escape")
        assert snapshot() == before
        assert run() == {"out": 5}

        # A valid For can carry Boolean state but cannot produce numeric history.
        page.evaluate("""() => load({
            schema_version:2, layout:{},
            graph:{nodes:[
                {id:"count",op:{constant:3}},
                {id:"initial",op:{constant:true}},
                {id:"next",op:{for_loop:{body:{id:"keep",version:1}}},inputs:["count","initial"]},
                {id:"out",op:"display",inputs:["next"]}
            ]},
            subgraphs:[{id:"keep",version:1,output:"value",graph:{nodes:[
                {id:"value",op:{param:{index:0,ty:"bool"}}},
                {id:"i",op:{param:{index:1,ty:"number"}}}
            ]}}]
        }, "真偽値ループ")""")
        assert run() == {"out": True}
        for pin in (False, True):
            open_menu("next", pin)
            assert not action.count()
            page.keyboard.press("Escape")

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en For histories, reuse, While exclusion, zero iterations, undo and reload")
