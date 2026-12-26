"""Edit only the previewed branch's privately owned constants in offline Chromium."""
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

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def ref(version):
    return {"id": "処理", "version": version}


# Equal definition and literal IDs across versions make retargeting visible.
values = ["待機", "停止中", "不明", 4, 9]
document = {
    "schema_version": 2, "layout": {},
    "subgraphs": [{**ref(i), "output": "literal", "graph": {"nodes": [
        {"id": "literal", "op": {"constant": value}}
    ]}} for i, value in enumerate(values, 1)],
    "graph": {"nodes": [
        {"id": "key", "op": {"constant": "停止"}},
        {"id": "text", "op": {"text_branch": {
            "arms": {"測定開始": ref(1), "停止": ref(2)}, "default": ref(3)}}, "inputs": ["key"]},
        {"id": "status", "op": "display", "inputs": ["text"]},
        {"id": "flag", "op": {"constant": True}},
        {"id": "guard", "op": {"branch": {
            "when_true": ref(4), "when_false": ref(5)}}, "inputs": ["flag"]},
        {"id": "number", "op": "display", "inputs": ["guard"]},
    ]},
}


def literal(doc, version):
    target, = [d for d in doc["subgraphs"] if d["id"] == "処理" and d["version"] == version]
    return target["graph"]["nodes"][0]["op"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    preview = page.locator("#nodes .inlineBranchBody")
    choice = preview.locator(".branchChoice")
    pencil = preview.locator('.branchDiagram .loopConstantEdit[data-body-id="literal"]')
    dialog = page.locator("#loopConstantDialog")
    field = dialog.locator("#loopConstantValue")
    apply = dialog.locator("#loopConstantApply")
    cancel = dialog.locator("#loopConstantCancel")

    def snapshot():
        return page.evaluate("str([project, scope, undo, redo, dirty])")

    def load(doc, owner="text"):
        page.evaluate("doc => load(doc, '分岐')", doc)
        page.locator(f'#nodes .node[data-id="{owner}"] .branchExpand').click()
        expect(preview).to_be_visible()

    def run(status="停止中", number=4, panel=False):
        page.click("#dashRun" if panel else "#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"status": status, "number": number}, page.inner_text("#report")

    def verify_ready():
        expect(pencil).to_be_visible()
        expect(pencil).to_be_enabled()
        pencil.click()
        expect(dialog).to_be_visible()
        cancel.click()
        expect(dialog).to_have_count(0)

    def save_reload(version, value):
        owner = "text" if version == 1 else "guard"
        page.locator(f'#nodes .node[data-id="{owner}"] .branchExpand').click()
        choice.select_option(value="0")
        expect(pencil).to_be_enabled()
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        verify_ready()
        doc = json.loads(data.decode("utf-8"))
        assert literal(doc, version)["constant"] == value
        branch = next(n for n in doc["graph"]["nodes"] if n["id"] == "text")
        assert branch["op"]["text_branch"]["arms"]["測定開始"] == ref(1)
        name = f"枝-{version}-{lang}"
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        assert literal(page.evaluate("project"), version)["constant"] == value

    def verify_change(version, value, number=4):
        want = deepcopy(document)
        literal(want, version)["constant"] = value
        expect(dialog).to_have_count(0)
        assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 1, 0, True]
        assert page.evaluate("project") == want
        expect(choice).to_have_value("0")
        expect(pencil).to_be_focused()
        run(number=number)
        page.click("#undo")
        assert page.evaluate("project") == document
        run()
        page.click("#redo")
        assert page.evaluate("project") == want
        save_reload(version, value)
        run(number=number)

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        load(document)
        run()
        before = snapshot()
        expect(choice.locator("option:checked")).to_contain_text("停止")
        choice.select_option(value="0")
        expect(choice.locator("option:checked")).to_contain_text("測定開始")
        expect(pencil).to_be_visible()
        assert snapshot() == before
        page.dispatch_event("#search", "compositionstart")
        pencil.evaluate("b => b.click()")
        expect(dialog).to_have_count(0)
        page.dispatch_event("#search", "compositionend")
        pencil.click()
        expect(field).to_have_value("待機")
        expect(dialog.locator("#loopConstantTitle")).to_have_text(
            "分岐内の定数を編集" if lang == "ja" else "Edit branch constant")
        expect(dialog.locator("#loopConstantSource")).to_contain_text("処理 @1")
        field.fill("取消")
        cancel.click()
        expect(dialog).to_have_count(0)
        assert snapshot() == before

        # Preserve the wired key while changing the other branch's output.
        pencil.click()
        field.evaluate("f => { f.focus(); f.select(); }")
        cdp.send("Input.imeSetComposition", {"text": "そくてい", "selectionStart": 4, "selectionEnd": 4})
        assert page.evaluate("composing")
        apply.evaluate("b => b.click()")
        expect(dialog).to_be_visible()
        assert snapshot() == before
        text = "測定開始 / Start か\u3099😀"
        cdp.send("Input.insertText", {"text": text})
        apply.click()
        verify_change(1, text)
        page.click("#front")
        page.fill('#dashboard [data-input="key"] textarea', "測定開始")
        run(status=text, panel=True)
        page.click("#diagram")

        # The active Boolean arm changes immediately on the next execution.
        load(document, "guard")
        before = snapshot()
        pencil.click()
        expect(field).to_have_value("4")
        field.fill("NaN")
        apply.click()
        expect(field).to_have_attribute("aria-invalid", "true")
        assert snapshot() == before
        field.fill("42")
        apply.click()
        verify_change(4, 42, number=42)

        # Save, a stopped debugger and an unrelated runtime error must not
        # leave the open preview without its editor until the next redraw.
        load(document)
        if not page.locator("#debugBar").is_visible():
            page.click("#debugToggle")
        page.click("#debugStart")
        page.wait_for_function("dbg.state === 'paused'")
        assert not pencil.count() or pencil.is_disabled()
        page.click("#toolbarStop")
        page.wait_for_function("dbg.state === 'stopped'")
        verify_ready()
        broken = deepcopy(document)
        broken["graph"]["nodes"][4]["inputs"] = []
        load(broken)
        page.click("#run")
        page.wait_for_function("!job")
        expect(page.locator("#report")).to_contain_text("ARITY")
        verify_ready()

        # Two arms to one target and a separate caller both make the target shared.
        for problem in ("alias", "call", "missing", "ambiguous"):
            doc = deepcopy(document)
            spec = doc["graph"]["nodes"][1]["op"]["text_branch"]
            if problem == "alias":
                spec["arms"]["Start"] = ref(1)
            elif problem == "call":
                doc["graph"]["nodes"].append({"id": "also", "op": {"call": ref(1)}})
            elif problem == "missing":
                spec["arms"]["測定開始"] = ref(99)
            else:
                doc["subgraphs"].append(deepcopy(doc["subgraphs"][0]))
            load(doc)
            before = snapshot()
            choice.select_option(value="0")
            expect(preview.locator(".loopConstantEdit")).to_have_count(0)
            if problem in ("missing", "ambiguous"):
                expect(preview.locator(".branchMissing")).to_be_visible()
            else:
                expect(preview.locator(".branchBodyNode")).to_be_visible()
            assert snapshot() == before

        # A unique arm in a shared caller must be protected as well.
        nested = deepcopy(document)
        wrapper = {"id": "wrapper", "version": 1}
        nested["subgraphs"].append({**wrapper, "output": "text",
                                    "graph": {"nodes": nested["graph"]["nodes"][:2]}})
        nested["graph"]["nodes"] = [
            {"id": identifier, "op": {"call": wrapper}} for identifier in ("first", "second")
        ]
        page.evaluate("doc => load(doc, '共有の親')", nested)
        page.dblclick('#nodes .node[data-id="first"]')
        page.click('#nodes .node[data-id="text"] .branchExpand')
        expect(preview.locator(".branchBodyNode")).to_be_visible()
        expect(preview.locator(".loopConstantEdit")).to_have_count(0)

        # A reference introduced after opening must invalidate the pending edit.
        load(document)
        pencil.click()
        field.fill("古い対象")
        page.evaluate("node('text').op.text_branch.default = {id:'処理', version:2}")
        before = snapshot()
        apply.click()
        expect(dialog).to_be_visible()
        assert page.inner_text("#loopConstantError").strip()
        assert snapshot() == before
        cancel.click()
        expect(dialog).to_have_count(0)

    assert not errors, errors
    browser.close()
    print("OK: ja/en private branch literals, exact versions, IME, run, save/reload and undo")
