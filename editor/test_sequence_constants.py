"""Edit private step and cleanup constants without leaving the sequence preview."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def ref(version):
    return {"id": "処理", "version": version}


def body(version):
    # Same IDs across versions. The zero additions force both scrollbars.
    return {**ref(version), "output": "sum", "graph": {"nodes": [
        {"id": "in", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "a", "op": {"constant": 0}},
        {"id": "b", "op": {"constant": 0}},
        {"id": "amount", "op": {"constant": version}},
        {"id": "c", "op": {"constant": 0}},
        {"id": "x", "op": "add", "inputs": ["in", "a"]},
        {"id": "y", "op": "add", "inputs": ["x", "b"]},
        {"id": "z", "op": "add", "inputs": ["y", "c"]},
        {"id": "sum", "op": "add", "inputs": ["z", "amount"]},
    ]}}


document = {
    "schema_version": 2, "layout": {}, "subgraphs": [body(v) for v in (1, 2, 3)],
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 17}},
        {"id": "run", "op": {"sequence": {
            "steps": [ref(1), ref(2)], "cleanup": ref(3)}}, "inputs": ["seed"]},
        {"id": "out", "op": "display", "inputs": ["run"]},
    ]},
}


def amount(doc, version):
    target, = [d for d in doc["subgraphs"] if d["id"] == "処理" and d["version"] == version]
    return next(n["op"] for n in target["graph"]["nodes"] if n["id"] == "amount")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="run"]')
    detail = card.locator(".sequenceDetail")
    stage = detail.locator(".branchStage")
    pencil = detail.locator('.loopConstantEdit[data-body-id="amount"]')
    dialog = page.locator("#loopConstantDialog")
    field = dialog.locator("#loopConstantValue")
    apply = dialog.locator("#loopConstantApply")

    def preview(doc, key):
        page.evaluate("doc => load(doc, '順次領域')", doc)
        card.locator(".sequenceExpand").click()
        card.locator(f'.sequencePreview[data-step="{key}"]').click()
        expect(detail.locator(".branchDiagram")).to_be_visible()

    def snapshot():
        return page.evaluate("str([project, scope, undo, redo, dirty])")

    def scroll():
        return stage.evaluate("s => [s.scrollLeft, s.scrollTop]")

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        # Only ordinary steps contribute to the result. Cleanup gets the original seed.
        for key, version, expected, ja, en in (
            ("1", 2, 24, "手順内の定数を編集", "Edit step constant"),
            ("cleanup", 3, 20, "後始末の定数を編集", "Edit cleanup constant"),
        ):
            preview(document, key)
            before = snapshot()
            stage.evaluate("s => s.scrollTo(55, 80)")
            page.dispatch_event("#search", "compositionstart")
            pencil.evaluate("b => b.click()")
            expect(dialog).to_have_count(0)
            page.dispatch_event("#search", "compositionend")
            pencil.click()
            offset = scroll()
            assert min(offset) > 0, offset
            expect(dialog.locator("#loopConstantTitle")).to_have_text(ja if lang == "ja" else en)
            expect(field).to_have_value(str(version))
            field.fill("6")
            field.dispatch_event("compositionstart")
            apply.evaluate("b => b.click()")
            expect(dialog).to_be_visible()
            assert snapshot() == before
            field.dispatch_event("compositionend")
            field.fill("NaN")
            apply.click()
            expect(field).to_have_attribute("aria-invalid", "true")
            assert snapshot() == before
            field.fill("6")
            apply.click()
            expect(dialog).to_have_count(0)
            expect(pencil).to_be_focused()
            assert scroll() == offset
            updated = deepcopy(document)
            amount(updated, version)["constant"] = 6
            assert page.evaluate("project") == updated
            assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 1, 0, True]
            run(expected)
            with page.expect_download() as download:
                page.click("#save")
            saved = json.loads(download.value.path().read_bytes())
            assert amount(saved, version)["constant"] == 6
            expect(pencil).to_be_enabled()
            page.click("#undo")
            assert page.evaluate("project") == document
            run(20)
            page.click("#redo")
            assert page.evaluate("project") == updated

        for problem in ("repeat", "cleanup", "call"):
            doc = deepcopy(document)
            seq = doc["graph"]["nodes"][1]["op"]["sequence"]
            if problem == "repeat":
                seq["steps"].append(ref(2))
            elif problem == "cleanup":
                seq["cleanup"] = ref(2)
            else:
                doc["graph"]["nodes"].append({"id": "other", "op": {"call": ref(2)}, "inputs": ["seed"]})
            preview(doc, "cleanup" if problem == "cleanup" else "1")
            expect(detail.locator(".loopConstantEdit")).to_have_count(0)
            assert page.evaluate("project") == doc

        # A once-private target can become shared while a dialog is open.
        preview(document, "1")
        pencil.click()
        field.fill("8")
        page.evaluate("node('run').op.sequence.steps.push({id:'処理',version:2})")
        before = snapshot()
        apply.click()
        expect(dialog).to_be_visible()
        assert page.inner_text("#loopConstantError").strip() and snapshot() == before
        dialog.locator("#loopConstantCancel").click()
        expect(dialog).to_have_count(0)

    assert not errors, errors
    browser.close()
    print("OK: ja/en step and cleanup constants, exact ownership, IME, focus, scroll, save and undo")
