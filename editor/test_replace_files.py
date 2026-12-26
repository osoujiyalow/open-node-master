"""IDE-008. Preview multiple .onm files, then download only selected edited copies."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def document(name):
    return {
        "schema_version": 2,
        "graph": {"nodes": [
            {"id": "A", "label": "A 測定 / A test", "op": {"constant": "A " + name}},
            {"id": "out", "label": "出力 / Output", "op": "display", "inputs": ["A"]},
        ]},
        "subgraphs": [],
        "layout": {"annotations": {"main": [{"id": "A", "text": name, "x": 12, "y": 34}]}},
    }


def upload(name, content):
    data = content if isinstance(content, bytes) else json.dumps(content, ensure_ascii=False).encode("utf-8")
    return {"name": name + ".onm", "mimeType": "application/json", "buffer": data}


current, first, second = (document(name) for name in ("current", "first", "second"))
good = [upload("first", first), upload("second", second)]
invalid = upload("invalid", b'{"schema_version":2,"graph":{"nodes":[],"nodes":[]}}')

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors, workers = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("worker", lambda worker: workers.append(worker.url))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    dialog = page.locator("#replaceDialog")
    files = dialog.locator("#replaceFiles")
    preview = dialog.locator("#replacePreview")
    apply = dialog.locator("#replaceApply")
    checks = dialog.locator(".replaceCheck")
    error = dialog.locator("#replaceError")
    download = dialog.locator(".replaceDownload")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def open_dialog():
        page.click("#replaceLabels")
        dialog.wait_for()
        page.fill("#replaceQuery", "A")
        page.fill("#replaceWith", "B")
        page.select_option("#replaceMode", "whole")

    def row(index, locale):
        return dialog.locator(f'.replaceCheck[data-document="{index}"][data-locale="{locale}"]')

    def select_files():
        count = len(workers)
        files.set_input_files(good)
        preview.click()
        row(2, "en").wait_for()
        assert len(workers) > count
        assert not error.text_content().strip()
        assert checks.count() == 6
        assert not dialog.locator(".replaceCheck:checked").count()
        assert snapshot() == before

    def verify_copy(stem, original, label):
        download.first.wait_for()
        assert dialog.is_visible() and download.count() == 1
        with page.expect_download() as saved:
            download.click()
        assert saved.value.suggested_filename == stem + "-edited.onm"
        data = saved.value.path().read_bytes()
        expected = deepcopy(original)
        expected["graph"]["nodes"][0]["label"] = label
        # Compare the entire canonical document, including IDs, operators, notes and wires.
        decoded = page.evaluate("""async ([bytes, expected]) => {
            const copy = await readProjectBytes(new Uint8Array(bytes).buffer);
            const wanted = await encodeProject(expected);
            if (copy.issue || wanted.issue) throw Error(copy.issue || wanted.issue);
            return [copy.project, wanted.project];
        }""", [list(data), expected])
        assert decoded[0] == decoded[1]
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, 'first-edited')", current)
        before = snapshot()
        open_dialog()
        files.set_input_files([good[0]])
        preview.click()
        row(1, "ja").check()
        apply.click()
        page.wait_for_function("document.getElementById('replaceError').textContent.trim().length > 0")
        assert not download.count() and snapshot() == before
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        page.evaluate("doc => load(doc, '編集中')", current)
        before = snapshot()
        open_dialog()
        files.set_input_files([good[0], invalid])
        preview.click()
        page.wait_for_function("document.getElementById('replaceError').textContent.trim().length > 0")
        assert error.is_visible() and not checks.count() and not download.count()
        assert snapshot() == before
        # A generated copy must never target another selected original.
        files.set_input_files([good[0], upload("first-edited", second)])
        preview.click()
        row(1, "ja").wait_for()
        row(0, "en").check()
        row(1, "ja").check()
        apply.click()
        page.wait_for_function("document.getElementById('replaceError').textContent.trim().length > 0")
        assert not download.count() and snapshot() == before
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        open_dialog()
        select_files()
        row(1, "ja").check()
        apply.click()
        verify_copy("first", first, "B 測定 / A test")
        assert snapshot() == before

        open_dialog()
        select_files()
        row(0, "ja").check()
        row(2, "en").check()
        apply.click()
        verify_copy("second", second, "A 測定 / B test")
        expected = deepcopy(current)
        expected["graph"]["nodes"][0]["label"] = "B 測定 / A test"
        assert page.evaluate("project") == expected
        assert page.evaluate("[dirty, undo.length, redo.length]") == [True, 1, 0]
        page.click("#undo")
        assert page.evaluate("project") == current
        page.click("#redo")
        assert page.evaluate("project") == expected

    assert not errors, errors
    browser.close()
    print("OK: ja/en multi-file preview, invalid input, external-only and mixed selection, copies and undo")
