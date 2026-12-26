"""IDE-010. Compare base, dirty local and external revisions with the real offline worker."""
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


def definition(version, value):
    return {"id": "測定😀", "version": version, "output": "n2",
            "graph": {"nodes": [{"id": "n2", "op": {"constant": value}}]}}


base = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "n1", "op": {"constant": 10}},
        {"id": "n2", "op": {"constant": 1}},
    ]},
    "subgraphs": [definition(1, 1), definition(2, 1)],
    "layout": {"onm3": {"main": {"n1": {"x": 10, "y": 0}, "n2": {"x": 10, "y": 140}}}},
}
different = deepcopy(base)
different["graph"]["nodes"][1]["op"]["constant"] = 3
deleted = deepcopy(base)
deleted["graph"]["nodes"].pop()
ambiguous = deepcopy(base)
ambiguous["subgraphs"].append(definition(1, 3))
movement = deepcopy(base)
movement["layout"]["onm3"]["main"]["n1"]["x"] = 30
broken = b'{"schema_version":2, "graph":'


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
    summary = dialog.locator("#compareSummary")
    error = dialog.locator("#compareError")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def upload(doc, name, selector="#externalFile"):
        data = doc if isinstance(doc, bytes) else json.dumps(doc, ensure_ascii=False).encode("utf-8")
        page.set_input_files(selector, {"name": name + ".onm", "mimeType": "application/json",
                                        "buffer": data})

    def check(edits, references, layout):
        page.wait_for_function(r"""() => {
            const text = document.querySelector('#compareSummary').textContent;
            return (text.match(/\d+/g) || []).length >= 3 ||
                   document.querySelector('#compareError').textContent.trim().length > 0;
        }""")
        assert not error.text_content().strip(), error.text_content()
        text = summary.inner_text()
        assert list(map(int, re.findall(r"\d+", text)))[-3:] == [edits, references, layout], text
        assert rows.count() == edits + references + layout
        for kind, count in (("edit", edits), ("reference", references), ("layout", layout)):
            assert dialog.locator(f'#compareRows > li[data-kind="{kind}"]').count() == count
        assert snapshot() == before
        return text

    def failed():
        page.wait_for_function("document.querySelector('#compareError').textContent.trim().length > 0")
        assert error.is_visible() and rows.count() == 0
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("""doc => {
            load(doc, '手元の未保存版');
            change(() => {
                node('n2').op.constant = 2;
                project.layout.onm3.main.n1.x = 20;
            });
        }""", base)
        local = page.evaluate("project")
        assert page.evaluate("[dirty, undo.length]") == [True, 1]
        before = snapshot()
        page.click("#compare")
        page.check("#conflictMode")
        assert page.locator("#externalFile").is_visible()
        upload(base, "基準", "#compareFile")
        assert rows.count() == 0 and snapshot() == before
        count = len(workers)
        upload(different, "競合")
        labels.add(check(1, 0, 0))
        assert "n2" in rows.inner_text() and len(workers) > count
        upload(local, "同じ変更")
        check(0, 0, 0)
        upload(deleted, "削除")
        check(1, 0, 0)
        assert "n2" in rows.inner_text()
        upload(ambiguous, "参照候補")
        check(0, 1, 0)
        message = rows.inner_text()
        assert "測定😀" in message and re.search(r"(?<!\d)0\D+2(?!\d)", message), message
        upload(movement, "配置")
        check(0, 0, 1)
        assert "n1" in rows.inner_text() and "x" in rows.inner_text()
        upload(broken, "外部破損")
        failed()
        assert ("外部版" if lang == "ja" else "External") in error.inner_text()
        upload(different, "復旧")
        check(1, 0, 0)
        upload(broken, "基準破損", "#compareFile")
        failed()
        assert ("基準版" if lang == "ja" else "Base") in error.inner_text()
        page.uncheck("#conflictMode")
        assert not page.locator("#externalFile").is_visible()
        assert not error.inner_text().strip() and rows.count() == 0
        page.check("#conflictMode")
        upload(different, "外部版先行")
        assert rows.count() == 0
        upload(base, "基準再選択", "#compareFile")
        check(1, 0, 0)
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        page.click("#undo")
        assert page.evaluate("node('n2').op.constant") == 1
        assert page.evaluate("project.layout.onm3.main.n1.x") == 10

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en worker conflicts, equal edits, deletion, candidate indices, movement, recovery and undo")
