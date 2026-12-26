"""IDE-009. Compare an old file with a live, unsaved project in the offline editor."""
from copy import deepcopy
import json
import re
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
original = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "n1", "op": {"constant": 2}},
        {"id": "n2", "op": {"constant": 5}},
        {"id": "測定😀", "op": "subtract", "inputs": ["n1", "n2"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {
        "n1": {"x": 10, "y": 0}, "n2": {"x": 10, "y": 140}, "測定😀": {"x": 300, "y": 0},
    }}},
}
rewired = deepcopy(original)
rewired["graph"]["nodes"][2]["inputs"].reverse()
unsafe_id = '<img src=x onerror="window.injected=1">温度'
unsafe = deepcopy(original)
unsafe["graph"]["nodes"].append({"id": unsafe_id, "op": {"constant": 0}})


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors, workers = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("worker", lambda w: workers.append(w.url))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#compareDialog")
    rows = dialog.locator("#compareRows > li")
    semantic = dialog.locator('#compareRows > li[data-kind="semantic"]')
    layout = dialog.locator('#compareRows > li[data-kind="layout"]')
    summary = dialog.locator("#compareSummary")
    error = dialog.locator("#compareError")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def open_dialog():
        page.click("#compare")
        dialog.wait_for(state="visible")
        assert snapshot() == before

    def compare(doc, filename):
        data = doc if isinstance(doc, bytes) else json.dumps(doc, ensure_ascii=False).encode("utf-8")
        page.set_input_files("#compareFile", {
            "name": filename + ".onm", "mimeType": "application/json", "buffer": data,
        })

    def check_counts(expected_semantic, expected_layout):
        page.wait_for_function("""([s,l]) => {
            const count = k => document.querySelectorAll('#compareRows > li[data-kind="' + k + '"]').length;
            return count("semantic") === s && count("layout") === l &&
                document.querySelector("#compareSummary")?.textContent.trim() &&
                !document.querySelector("#compareError")?.textContent.trim();
        }""", arg=[expected_semantic, expected_layout])
        text = summary.inner_text()
        assert [int(n) for n in re.findall(r"\d+", text)][-2:] == [expected_semantic, expected_layout], text
        assert rows.count() == expected_semantic + expected_layout
        assert snapshot() == before
        return text

    def close_dialog():
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("""doc => {
            load(doc, "編集中");
            change(() => { project.layout.onm3.main.n1.x = 20; });
        }""", original)
        assert page.evaluate("[dirty, undo.length]") == [True, 1]
        before = snapshot()
        count = len(workers)
        open_dialog()
        compare(original, "移動")
        labels.add(check_counts(0, 1))
        assert len(workers) > count
        assert "n1" in layout.inner_text()
        compare(rewired, "配線と移動")
        check_counts(1, 1)
        assert "測定😀" in semantic.inner_text()
        assert "n1" in layout.inner_text()
        close_dialog()

        open_dialog()
        compare(unsafe, "削除済み")
        check_counts(1, 1)
        assert unsafe_id in semantic.text_content()
        assert not dialog.locator("img").count() and not page.evaluate("!!window.injected")
        compare(b'{"schema_version":2,"graph":', "破損")
        page.wait_for_function("document.querySelector('#compareError')?.textContent.trim().length > 0")
        assert error.is_visible() and error.inner_text().strip()
        assert rows.count() == 0 and snapshot() == before
        compare(original, "再試行")
        check_counts(0, 1)
        close_dialog()
        page.click("#undo")
        assert page.evaluate("project.layout.onm3.main.n1.x") == 10

    before = snapshot()
    # Resolve an older file read after a newer comparison has completed.
    open_dialog()
    page.evaluate("""() => {
        const read = File.prototype.arrayBuffer;
        File.prototype.arrayBuffer = function() {
            if (this.name !== "late.onm") return read.call(this);
            return new Promise(resolve => {
                window.resumeRead = () => resolve(read.call(this));
            });
        };
    }""")
    compare(unsafe, "late")
    page.wait_for_function("!!window.resumeRead")
    compare(original, "same")
    page.wait_for_function("document.getElementById('compareSummary').textContent.includes('No differences')")
    page.evaluate("window.resumeRead()")
    check_counts(0, 0)
    compare(b'{"schema_version":2,"schema_version":1,"graph":{"nodes":[]}}', "duplicate")
    page.wait_for_function("document.getElementById('compareError').textContent.length > 0")
    assert rows.count() == 0
    ports = deepcopy(original)
    ports["subgraphs"] = [{"id":"long" + "測"*230 + "😀tail","version":1,"output":"n1",
                           "graph":{"nodes":[{"id":"n1","op":{"constant":1}}]}}]
    compare(ports, "ports")
    page.wait_for_function("document.querySelectorAll('#compareRows > li').length === 2")
    assert "Graph ports" in rows.first.inner_text() and "😀tail" in rows.first.inner_text()
    assert "Graph ports" not in rows.last.inner_text() and "n1" in rows.last.inner_text()
    many = deepcopy(original)
    many["graph"]["nodes"].extend({"id": f"z{i:03}", "op":{"constant":i}} for i in range(51))
    compare(many, "many")
    page.wait_for_function("document.querySelectorAll('#compareRows > li').length === 50")
    page.locator("#compareNext").press("Enter")
    assert rows.count() == 1 and "z050" in rows.inner_text()
    assert page.evaluate("document.activeElement.id") == "comparePrev"
    close_dialog()
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en worker compare, layout, wiring, literal IDs, JSON errors and unsaved edits")
