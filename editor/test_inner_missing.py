"""Missing data sources inside expanded loops, branches and sequences offline."""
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
        "for_loop": ({"body": new}, ["seed", "seed"]),
        "while_loop": ({"body": new, "max_iterations": 3}, ["seed"]),
        "branch": ({"when_true": new, "when_false": old}, ["flag"]),
        "text_branch": ({"arms": {"開始": new, "停止": old}, "default": old}, ["key"]),
        "sequence": ({"steps": [new, old]}, ["seed"]),
    }[kind]

    def body(ref):
        nodes = [
            {"id": "seed", "op": {"constant": 2}},
            {"id": "ready", "op": {"constant": True}},
            {"id": "差", "op": "subtract", "inputs": ["seed", "測定値"]},
            # An empty input and a missing order prerequisite are not missing data sources.
            {"id": "draft", "op": "add", "inputs": ["", "seed"], "after": ["ready", "先行"]},
        ]
        if kind.endswith("_loop") or kind == "sequence":
            nodes[0]["op"] = {"param": {"index": 0, "ty": "number"}}
        if kind.endswith("_loop"):
            nodes.append({"id": "i", "op": {"param": {"index": 1, "ty": "number"}}})
        if ref == old:
            nodes.append({"id": "測定値", "op": {"constant": 1}})
        stop = {"stop": "ready"} if kind == "while_loop" else {}
        return {**ref, **stop, "graph": {"nodes": nodes}, "output": "差"}

    # The source exists in both the parent and the older version, but neither
    # one can resolve the reference in revision 2.
    return {"schema_version": 2, "layout": {}, "subgraphs": [body(old), body(new)],
            "graph": {"nodes": [
                {"id": "seed", "op": {"constant": 2}},
                {"id": "測定値", "op": {"constant": 9}},
                {"id": "key", "op": {"constant": "開始"}},
                {"id": "flag", "op": {"constant": True}},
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
    marked = stage.locator("svg path.missingSource")
    second = stage.locator('svg path[data-target="差"][data-index="1"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, result])")

    def inspect(lang):
        expect(stage).to_be_visible()
        expect(marked).to_have_count(1)
        expect(marked).to_have_attribute("data-target", "差")
        expect(marked).to_have_attribute("data-index", "1")
        assert marked.get_attribute("data-source") is None
        expect(second).to_have_count(1)
        expect(marked).to_have_css("stroke", "rgb(179, 42, 69)")
        assert marked.evaluate("""p => !p.classList.contains('order') &&
            getComputedStyle(p).strokeDasharray !== 'none' &&
            p.getTotalLength() > 0 && p.getTotalLength() < 100"""), marked.get_attribute("d")
        title = marked.locator("title")
        expect(title).to_have_count(1)
        expect(title).to_contain_text("測定値")
        target = stage.locator(':is(.loopBodyNode, .branchBodyNode)[data-body-id="差"]')
        assert title.text_content() in target.get_attribute("aria-label")
        expect(title).to_contain_text("接続元が見つかりません" if lang == "ja" else "Missing source")
        expect(title).to_contain_text("入力 2" if lang == "ja" else "Input 2")
        expect(stage.locator('path[data-source="seed"][data-target="差"][data-index="0"]')).to_have_count(1)
        expect(stage.locator('path.order[data-source="ready"][data-target="draft"]')).to_have_count(1)
        expect(page.locator("#wires path.missingSource, #nodes .pin.missingSource")).to_have_count(0)
        assert snapshot() == before

    def resolved(source):
        # The expanded diagram must still be present after the switch or repair.
        expect(stage).to_be_visible()
        expect(second).to_have_attribute("data-source", source)
        expect(marked).to_have_count(0)

    for kind in ("for_loop", "while_loop", "branch", "text_branch", "sequence"):
        page.evaluate("doc => load(doc, '内部の入力')", fixture(kind))
        before = snapshot()
        toggle = "loop" if kind.endswith("_loop") else "sequence" if kind == "sequence" else "branch"
        owner.locator("." + toggle + "Expand").click()
        if toggle == "sequence":
            owner.locator('.sequencePreview[data-step="0"]').click()
        for lang in ("ja", "en"):
            expect(page.locator("html")).to_have_attribute("lang", lang)
            inspect(lang)
            page.click("#lang")

        if toggle == "branch":
            choice = owner.locator(".branchChoice")
            choice.select_option(index=1)
            resolved("測定値")
            choice.select_option(index=0)
            inspect("ja")
        elif toggle == "sequence":
            for key in ("1", "0"):
                owner.locator(".sequenceOverview").click()
                owner.locator(f'.sequencePreview[data-step="{key}"]').click()
                if key == "1":
                    resolved("測定値")
                else:
                    inspect("ja")
        else:
            page.evaluate("change(() => { defs()[1].graph.nodes[2].inputs[1] = 'seed'; })")
            if not stage.is_visible():
                owner.locator(".loopExpand").click()
            resolved("seed")
            page.click("#undo")
            if not stage.is_visible():
                owner.locator(".loopExpand").click()
            assert page.evaluate("project") == fixture(kind)
            before = snapshot()
            inspect("ja")
    assert not errors, errors
    browser.close()
    print("OK: ja/en missing inner sources, exact slots, order and empty exclusions, scope, versions and repair")
