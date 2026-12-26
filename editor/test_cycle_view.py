"""ED-008: inspect dependency loops and jump to targets without running a project."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def subgraph(version, cycle):
    n = {"id": "内部", "op": {"constant": 42}}
    if cycle:
        n["after"] = ["内部"]
    return {"id": "計測", "version": version, "output": "内部", "graph": {"nodes": [n]}}


doc = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "a_blocked", "op": "display", "inputs": ["b_start"]},
        {"id": "b_start", "op": {"constant": 1}, "after": ["c_sum"]},
        {"id": "c_sum", "op": "add", "inputs": ["seed", "b_start"]},
        {"id": "seed", "op": {"constant": 2}},
        {"id": "z_other", "op": "display", "inputs": ["z_other"]},
    ]},
    "subgraphs": [subgraph(1, False), subgraph(2, True)],
    "layout": {},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        const original = execute;
        window.runCount = 0;
        execute = function(run, ...args) {
            if (run) window.runCount++;
            return original(run, ...args);
        };
    }""")
    button = page.locator("#cyclesOpen")
    dialog = page.locator("#cycleDialog")
    rows = dialog.locator("#cycleRows tr")
    status = dialog.locator("#cycleStatus")
    error = dialog.locator("#cycleError")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def open_view():
        button.click()
        expect(dialog).to_be_visible()
        assert dialog.evaluate("d => d.matches(':modal')")
        assert snapshot() == before

    def visit(i, scope, target):
        rows.nth(i).locator("button").click()
        expect(dialog).not_to_be_visible()
        assert page.evaluate("[scope, [...selected]]") == [scope, [target]]
        expect(page.locator(f'#nodes [data-id="{target}"]')).to_be_in_viewport()
        assert snapshot() == before

    empty_labels, headings = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("""doc => {
            load(doc, "循環の検査");
            change(() => { node("seed").label = "校正"; });
            change(() => { node("seed").label = "再校正"; });
        }""", doc)
        page.click("#undo")
        assert page.evaluate("[undo.length, redo.length]") == [1, 1]
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        button.evaluate("b => b.click()")
        expect(dialog).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")

        open_view()
        expect(rows).to_have_count(3)
        main_input, main_after, local = rows.all_inner_texts()
        assert "a_blocked" not in dialog.inner_text() and "z_other" not in dialog.inner_text()
        for text in (main_input, main_after):
            assert "b_start" in text and "c_sum" in text, text
        assert ("入力 2" if lang == "ja" else "Input 2") in main_input, main_input
        assert ("先行 1" if lang == "ja" else "Run after 1") in main_after, main_after
        assert "計測" in local and "内部" in local and "2" in local, local
        headings.add(main_after)
        page.dispatch_event("#search", "compositionstart")
        rows.last.locator("button").evaluate("b => b.click()")
        expect(dialog).to_be_visible()
        assert page.evaluate("scope") == 0
        page.dispatch_event("#search", "compositionend")
        visit(2, 2, "内部")
        open_view()
        visit(0, 0, "c_sum")
        open_view()
        visit(1, 0, "b_start")
        page.click("#redo")
        assert page.evaluate("node('seed').label") == "再校正"

        broken = {"schema_version": 2, "layout": {}, "subgraphs": [], "graph": {"nodes": [
            {"id": "broken", "op": "display", "inputs": ["missing"]},
        ]}}
        broken["subgraphs"] = [subgraph(1, False), subgraph(42, False)]
        broken["subgraphs"][1]["graph"] = broken["graph"]
        broken["graph"] = {"nodes": []}
        page.evaluate("doc => load(doc, '未解決')", broken)
        before = snapshot()
        open_view()
        expect(error).to_be_visible()
        assert error.inner_text().strip()
        expect(error).to_contain_text("計測 @42")
        expect(rows).to_have_count(0)
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        assert snapshot() == before

        page.select_option("#example", label="bilingual")
        before = snapshot()
        open_view()
        expect(rows).to_have_count(0)
        expect(status).to_be_visible()
        expect(status).to_have_text("各グラフの入力と順序指定に循環はありません。" if lang == "ja" else "No cycles in input or ordering edges within graphs.")
        assert status.inner_text().strip()
        empty_labels.add(status.inner_text())
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        assert snapshot() == before
        assert page.evaluate("window.runCount === 0 && !job && !result")

    # A late result or a stale row must not move selection in a changed graph.
    ring = [{"id": f"r{i:03}", "op": {"constant": 1}, "after": [f"r{(i-1) % 101:03}"]}
            for i in range(101)]
    page.evaluate("nodes => load({schema_version:2, graph:{nodes}}, '101')", ring)
    before = snapshot()
    open_view()
    expect(rows).to_have_count(100)
    expect(dialog.locator("#cyclePrev")).to_be_disabled()
    dialog.locator("#cycleNext").click()
    expect(rows).to_have_count(1)
    expect(dialog.locator("#cycleNext")).to_be_disabled()
    dialog.locator("#cyclePrev").click()
    expect(rows).to_have_count(100)
    assert snapshot() == before
    page.evaluate("node('r000').after = []")
    rows.first.locator("button").click()
    expect(error).to_be_visible()
    expect(rows).to_have_count(0)
    assert page.evaluate("selected.size === 0 && !job && !window.runCount")
    page.keyboard.press("Escape")

    assert len(empty_labels) == len(headings) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en cycle paths, one-based ports, jumps, IME, invalid IDs, undo/redo, no run")
