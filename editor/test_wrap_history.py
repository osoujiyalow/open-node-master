"""Create a numeric For, its history and a display as one offline editor edit."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)

# Reserve default node names. No new output may replace the final-value display.
fixture = {"schema_version": 2, "subgraphs": [], "layout": {}, "graph": {"nodes": [
    {"id": "initial", "op": {"constant": 2}, "label": "初期値 / Initial"},
    {"id": "history1", "op": {"constant": 1}},
    {"id": "count1", "op": {"constant": 3}},
    {"id": "next", "op": "add", "inputs": ["initial", "history1"]},
    {"id": "display1", "op": "display", "inputs": ["next"]},
]}}


def verify(doc, count, direct):
    nodes = doc["graph"]["nodes"]
    main = {n["id"]: n for n in nodes}
    assert len(main) == len(nodes) == len(fixture["graph"]["nodes"]) + 2 + int(direct)
    body, = doc["subgraphs"]
    loop = main["next"]
    assert loop["op"]["for_loop"]["body"] == {"id": body["id"], "version": body["version"]}
    assert body["output"] == "next"
    source, state, step = loop["inputs"]
    assert (state, step) == ("initial", "history1")
    assert (source != "count1") == direct
    assert main[source]["op"] == {"constant": count}
    assert main["count1"]["op"] == {"constant": 3}
    assert main["display1"]["inputs"] == ["next"]
    history, = [n for n in nodes if n["op"] == "history"]
    assert history["inputs"] == ["next"]
    display, = [n for n in nodes if n["op"] == "display" and n["inputs"] == [history["id"]]]
    assert {history["id"], display["id"]} <= set(doc["layout"]["onm3"]["main"])
    return {"display1": 2 + count, display["id"]: list(range(3, 3 + count))}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#loopWrapDialog")
    history = dialog.locator("#loopWrapHistory")
    apply = dialog.locator("#loopWrapApply")
    iterations = dialog.locator("#loopWrapIterations")
    title = page.locator('#nodes .node[data-id="next"] .nodeTitle')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, [...selected]])")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def open_dialog(kind="for"):
        title.click(button="right")
        page.click(f'#menu [data-action="wrap-{kind}"]')
        expect(dialog).to_be_visible()

    def configure(count=3, direct=True):
        expect(history).to_be_visible()
        expect(history).not_to_be_checked()
        page.select_option("#loopWrapState", "initial")
        history.check()
        if direct:
            dialog.locator("#loopWrapDirect").check()
            iterations.fill("３" if count == 3 and lang == "ja" else str(count))
        else:
            page.select_option("#loopWrapCount", "count1")
        expect(history).to_be_checked()

    def cancel():
        dialog.locator("#loopWrapCancel").click()
        expect(dialog).to_be_hidden()

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="wrap_loop")
        title.click()
        page.click('#nodes [data-id="done"]', modifiers=["Shift"])
        open_dialog("while")
        expect(history).to_be_hidden()
        cancel()

        page.evaluate("""doc => {
            const nodes = doc.graph.nodes.filter(n => n.id !== "display1");
            doc.subgraphs.push({id:"nested", version:1, output:"next", graph:{nodes}});
            doc.graph.nodes = [
                {id:"invoke", op:{call:{id:"nested", version:1}}},
                {id:"out", op:"display", inputs:["invoke"]}
            ];
            load(doc, "内部 / Nested");
        }""", fixture)
        page.dblclick('#nodes [data-id="invoke"]')
        assert page.evaluate("current().id") == "nested"
        open_dialog()
        expect(history).to_be_hidden()
        cancel()

        page.evaluate("doc => load(doc, '加算 / Add')", fixture)
        original = page.evaluate("project")
        open_dialog()
        before = snapshot()
        configure()
        labels.add(history.evaluate("el => el.labels[0].textContent.trim()"))
        iterations.dispatch_event("compositionstart")
        apply.click()
        page.keyboard.press("Escape")
        expect(dialog).to_be_visible()
        assert snapshot() == before
        iterations.dispatch_event("compositionend")
        cancel()
        assert snapshot() == before

        for count, direct in ((3, False), (0, True), (3, True)):
            open_dialog()
            configure(count, direct)
            apply.click()
            expect(dialog).to_be_hidden()
            wrapped = page.evaluate("project")
            expected = verify(wrapped, count, direct)
            assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
            run(expected)
            page.click("#undo")
            assert page.evaluate("project") == original
            run({"display1": 3})
        page.click("#redo")
        assert page.evaluate("project") == wrapped
        run(expected)
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert verify(json.loads(data), 3, True) == expected
        name = "履歴-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                      "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)
        assert verify(page.evaluate("project"), 3, True) == expected
        run(expected)

    # The count and loop alone would fit exactly. Only the two history nodes
    # and links would overflow. Stage the large fixtures without drawing them.
    for budget in ("nodes", "links"):
        page.evaluate("""([doc, budget]) => {
            load(doc, "上限 / Limits");
            if (budget === "nodes") {
                while (nodes().length < 1023)
                    nodes().push({id:"filler" + nodes().length, op:{constant:0}});
            } else node("display1").after = Array(4092).fill("initial");
            selected = new Set(["next"]);
            openLoopWrap("for_loop");
        }""", [fixture, budget])
        before = snapshot()
        configure()
        apply.click()
        expect(dialog).to_be_visible()
        assert dialog.locator("#loopWrapError").inner_text().strip()
        assert snapshot() == before
        cancel()

    assert len(labels) == 2 and all(labels), labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en For history, scope, IME, cancel, 0/3, existing count, undo/redo, save and limits")
