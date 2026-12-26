"""Offline Rust diagnostics on arithmetic inputs in expanded control structures."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def fixture(kind):
    old, new = ({"id": "計測", "version": v} for v in (1, 2))
    spec, inputs = {
        "for_loop": ({"body": new}, ["左", "左"]),
        "while_loop": ({"body": new, "max_iterations": 3}, ["左"]),
        "branch": ({"when_true": new, "when_false": old}, ["flag"]),
        "text_branch": ({"arms": {"開始": new, "停止": old}, "default": old}, ["key"]),
        "sequence": ({"steps": [new, old]}, ["左"]),
    }[kind]

    def arithmetic(left=2, right=3):
        return [
            {"id": "左", "op": {"constant": left}},
            {"id": "右", "op": {"constant": right}},
            {"id": "flag", "op": {"constant": True}},
            {"id": "和", "op": "add", "inputs": ["左", "右"], "after": ["flag"]},
        ]

    def body(ref):
        nodes = arithmetic()
        if ref == new:
            if kind == "while_loop":
                nodes = arithmetic({"dtype": "i64", "value": "1"}, {"dtype": "u64", "value": "1"})
            else:
                nodes = arithmetic(2, "温度")
        if kind.endswith("_loop") or kind == "sequence":
            nodes.append({"id": "seed", "op": {"param": {"index": 0, "ty": "number"}}})
        if kind.endswith("_loop"):
            nodes.append({"id": "i", "op": {"param": {"index": 1, "ty": "number"}}})
        nodes.extend({"id": f"extra{i}", "op": {"constant": i}} for i in range(8))
        stop = {"stop": "flag"} if kind == "while_loop" else {}
        return {**ref, **stop, "graph": {"nodes": nodes}, "output": "和"}

    return {"schema_version": 2, "layout": {}, "subgraphs": [body(old), body(new)],
            "graph": {"nodes": arithmetic() + [
                {"id": "key", "op": {"constant": "開始"}},
                {"id": "owner", "op": {kind: spec}, "inputs": inputs},
                {"id": "out", "op": "display", "inputs": ["owner"]},
            ]}}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes .node[data-id="owner"]')
    stage = owner.locator(".loopDiagramStage, .branchDiagram")
    marked = stage.locator("svg path.wireIssue[data-wire-issue]")
    any_mark = page.locator(".wireIssue, [data-wire-issue]")

    for kind in ("for_loop", "while_loop", "branch", "text_branch", "sequence"):
        page.evaluate("doc => load(doc, '型の検査')", fixture(kind))
        toggle = "loop" if kind.endswith("_loop") else "sequence" if kind == "sequence" else "branch"
        owner.locator("." + toggle + "Expand").click()
        if toggle == "sequence":
            owner.locator('.sequencePreview[data-step="0"]').click()
        expect(stage).to_be_visible()
        expect(any_mark).to_have_count(0)
        code = "PROMOTION" if kind == "while_loop" else "TYPE"
        slots = (0, 1) if code == "PROMOTION" else (1,)
        view = owner.locator(".loopDiagram, .branchStage")
        offset = view.evaluate("v => {v.scrollTop = 45; return v.scrollTop}")
        assert offset > 0
        before = page.evaluate("str([project, undo, redo, dirty])")
        page.click("#check")
        page.wait_for_function("!job")
        expect(page.locator("#report")).to_contain_text(code)
        assert view.evaluate("v => v.scrollTop") == offset
        for lang in ("ja", "en"):
            expect(page.locator("html")).to_have_attribute("lang", lang)
            expect(stage.locator('path.order[data-target="和"]')).to_have_count(1)
            expect(marked).to_have_count(len(slots))
            # No duplicate marker on the parent graph's identical arithmetic inputs or order wires.
            expect(any_mark).to_have_count(len(slots))
            for index in slots:
                source = ("左", "右")[index]
                edge = stage.locator(f'path.wireIssue[data-wire-issue="{code}"][data-index="{index}"]'
                                     f'[data-source="{source}"][data-target="和"]')
                expect(edge).to_have_count(1)
                expect(edge).to_have_css("stroke", "rgb(179, 42, 69)")
                title = edge.locator("title")
                expect(title).to_have_count(1)
                dtype = ("i64", "u64")[index] if code == "PROMOTION" else ("文字列" if lang == "ja" else "Text")
                label = title.text_content()
                assert dtype in label and label.count(f"[{code}]") == 1, label
                reason = (("両入力に共通の数値型がありません", "The inputs have no common numeric type")
                          if code == "PROMOTION" else ("数値を接続してください", "Connect a numeric value"))
                assert reason[lang == "en"] in label, label
                assert ("入力 " if lang == "ja" else "Input ") + str(index + 1) in label
            assert page.evaluate("str([project, undo, redo, dirty])") == before
            page.click("#lang")

        if toggle == "branch":
            owner.locator(".branchChoice").select_option(index=1)
        elif toggle == "sequence":
            owner.locator(".sequenceOverview").click()
            owner.locator('.sequencePreview[data-step="1"]').click()
        else:
            page.evaluate("change(() => { const n = defs()[1].graph.nodes; "
                          "n[0].op.constant = 2; n[1].op.constant = 3; })")
            expect(any_mark).to_have_count(0)
            page.click("#check")
            page.wait_for_function("!job")
            assert page.evaluate("result?.valid"), page.locator("#report").inner_text()
        expect(stage.locator('path[data-source="右"][data-target="和"]')).to_have_count(1)
        expect(any_mark).to_have_count(0)

    assert not errors, errors
    browser.close()
    print("OK: ja/en inline arithmetic issues, exact slots and versions, order exclusion and repair")
