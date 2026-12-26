"""Scenario 12.3: find the wired text branch and run Japanese keys in either UI."""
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

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    search = page.locator("#diagramSearch")
    hits = page.locator("#diagramResults [data-palette-key]")
    wired = page.locator('#diagramResults [data-palette-key="text_branch"]')
    cards = page.locator("#nodes .node")
    field = page.locator("#dashboard .dash-field textarea")
    output = page.locator("#dashboard .dash-card output")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def commit(field, reading, text):
        field.focus()
        field.press("Control+a")
        cdp.send("Input.imeSetComposition", {
            "text": reading, "selectionStart": len(reading), "selectionEnd": len(reading),
        })
        assert page.evaluate("composing")
        assert field.input_value() == reading
        # No wait after commit. The following click must see the converted text.
        cdp.send("Input.insertText", {"text": text})

    def palette():
        box = page.locator("#canvas").bounding_box()
        page.mouse.click(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2, button="right")
        expect(search).to_be_focused()

    def verify_hits():
        expect(hits.first).to_have_attribute("data-palette-key", "case")
        expect(wired).to_have_count(1)
        expect(wired).to_be_visible()
        expect(wired).to_contain_text("文字列分岐" if lang == "ja" else "Text branch")
        expect(wired).to_contain_text("配線済みの例" if lang == "ja" else "Wired example")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {display: expected}, page.inner_text("#report")

    def run_panel(key, expected):
        page.click("#dashRun")
        page.wait_for_function("!job && !composing")
        expect(field).to_have_value(key)
        expect(output).to_have_text(str(expected))
        assert page.evaluate("id => node(id).op.constant", source) == key
        assert page.evaluate("result?.outputs") == {display: expected}

    def verify_single_call(key, target, expected):
        assert page.evaluate("id => node(id).op.constant", source) == key
        before = snapshot()
        if not page.evaluate("dbg.open"):
            page.click("#debugToggle")
        page.click("#debugStart")
        page.wait_for_function("dbg.state === 'paused'")
        page.click("#debugContinue")
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == "done", page.evaluate("dbg.error")
        assert page.evaluate("result.outputs") == {display: expected}
        calls = page.evaluate("dbg.calls")
        assert not page.evaluate("dbg.callsTruncated")
        # Main plus exactly one versioned definition. Equal outputs alone cannot
        # show whether Stop or the fallback ran.
        assert [call["graph"] for call in calls] == [None, target], calls
        assert calls[1]["parent"] == calls[0]["id"] and all(call["status"] for call in calls)
        assert snapshot() == before
        page.click("#debugToggle")

    for lang in ("ja", "en"):
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", index=1)
        expect(cards).to_have_count(0)
        note = "配線されたキー" if lang == "ja" else "wired key"
        page.fill("#search", "Ｃａｓｅ　Ｓｔｒｕｃｔｕｒｅ")
        expect(page.locator("#palette button").first).to_contain_text("ケース" if lang == "ja" else "Case")
        expect(page.locator("#palette .wiredExample")).to_have_text("配線済みの例" if lang == "ja" else "Wired example")
        page.fill("#search", "")
        palette()
        search.fill("ケース")
        search.press("Enter")
        expect(cards).to_have_count(1)
        pin = cards.locator('.pin[data-index="0"]')
        assert ("キー (文字列)" if lang == "ja" else "Key (text)") in pin.get_attribute("title")
        cards.locator(".caseExpand").click()
        expect(cards.locator(".caseFooter")).to_contain_text(note)
        page.click("#undo")
        expect(cards).to_have_count(0)
        before = snapshot()
        palette()
        for query in ("ケース", "ケースストラクチャー", "Case Structure", "ＣＡＳＥ   ＳＴＲＵＣＴＵＲＥ"):
            search.fill(query)
            verify_hits()
        search.press("Escape")
        assert snapshot() == before

        # Commit an IME query over an empty result list and click the new entry.
        palette()
        search.fill("no-such-function")
        expect(hits).to_have_count(0)
        commit(search, "けーすすとらくちゃー", "ケースストラクチャー")
        wired.click()
        expect(cards).to_have_count(3)
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        doc = page.evaluate("project")
        nodes = doc["graph"]["nodes"]
        source, = [n["id"] for n in nodes if "constant" in n["op"]]
        branch, = [n for n in nodes if "text_branch" in n["op"]]
        display, = [n["id"] for n in nodes if n["op"] == "display"]
        arms = branch["op"]["text_branch"]["arms"]
        assert arms["測定開始"] == arms["Start"] != arms["停止"] == arms["Stop"]
        for start, end in ((source, branch["id"]), (branch["id"], display)):
            expect(page.locator(f'#wires path[data-source="{start}"][data-target="{end}"]')).to_have_count(1)
        run(1)

        # Previewing Stop must not alter the running input, even on a new run.
        before = snapshot()
        page.click("#nodes .branchExpand")
        expect(page.locator("#nodes .branchNote")).to_contain_text(note)
        preview = page.locator("#nodes .branchChoice")
        preview.select_option(index=list(arms).index("停止"))
        expect(preview.locator("option:checked")).to_contain_text("停止")
        run(1)
        assert snapshot() == before

        page.click("#front")
        expect(field).to_have_value("測定開始")
        for reading, key, value in (("ていし", "停止", 0), ("そくていかいし", "測定開始", 1)):
            commit(field, reading, key)
            run_panel(key, value)
        for key, value in (("Stop", 0), ("Start", 1)):
            field.fill(key)
            run_panel(key, value)
        commit(field, "ていし", "停止")
        run_panel("停止", 0)
        page.click("#diagram")
        # Keep the shipped example unchanged. In the test document only,
        # route fallback to a different version with the same output as Stop.
        fallback = {**arms["停止"], "version": 2}
        page.evaluate("""([id, ref]) => change(() => {
            const branch = node(id).op.text_branch;
            project.subgraphs.push({...clone(lookup(branch.arms["停止"])), ...ref});
            branch.default = ref;
        })""", [branch["id"], fallback])
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        graph = {n["id"]: n for n in json.loads(data)["graph"]["nodes"]}
        assert graph[source]["op"]["constant"] == "停止"
        assert graph[branch["id"]]["op"]["text_branch"]["arms"] == arms
        assert graph[branch["id"]]["op"]["text_branch"]["default"] == fallback
        assert graph[branch["id"]]["inputs"] == [source]
        assert graph[display]["inputs"] == [branch["id"]]

        page.click("#lang")
        page.select_option("#example", index=1)
        expect(cards).to_have_count(0)
        name = "文字列分岐-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)
        run(0)
        verify_single_call("停止", arms["停止"], 0)
        page.click("#front")
        expect(field).to_have_value("停止")
        commit(field, "そくていかいし", "測定開始")
        run_panel("測定開始", 1)
        page.click("#diagram")
        verify_single_call("測定開始", arms["測定開始"], 1)
        page.click("#front")
        commit(field, "ていしちゅう", "停止中")
        run_panel("停止中", 0)
        page.click("#diagram")
        verify_single_call("停止中", fallback, 0)

    assert not errors, errors
    browser.close()
    print("OK: ja/en case search, wired branch, preview, CDP composition, UTF-8 reload and exact calls")
