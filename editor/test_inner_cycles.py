"""ED-008: show only the offline worker's reported cycle in an expanded body."""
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
        # The order slot is after[1], even though two input slots precede it.
        after = ["ready"]
        if ref == new:
            after.append("元" if kind == "while_loop" else "sum")
        nodes = [
            {"id": "seed", "op": {"constant": 2}},
            {"id": "ready", "op": {"constant": True}},
            {"id": "元", "op": "add", "inputs": ["seed", "seed"], "after": after},
            {"id": "sum", "op": "add", "inputs": ["元", "元"]},
            {"id": "out", "op": "add", "inputs": ["sum", "seed"]},
        ]
        if kind.endswith("_loop") or kind == "sequence":
            nodes[0]["op"] = {"param": {"index": 0, "ty": "number"}}
        if kind.endswith("_loop"):
            nodes.append({"id": "i", "op": {"param": {"index": 1, "ty": "number"}}})
        # Force vertical scrolling without adding dependencies to the cycle.
        nodes.extend({"id": f"n{i}", "op": {"constant": i}} for i in range(8))
        stop = {"stop": "ready"} if kind == "while_loop" else {}
        return {**ref, **stop, "graph": {"nodes": nodes}, "output": "out"}

    return {"schema_version": 2, "layout": {}, "subgraphs": [body(old), body(new)],
            "graph": {"nodes": [
                {"id": "seed", "op": {"constant": 2}},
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
    marked = stage.locator("svg path.cycleWire")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, result])")

    def inspect():
        expect(marked).to_have_count(total)
        expect(page.locator("#wires .cycleWire, #nodes .pin.cycleWire")).to_have_count(0)
        order = stage.locator("svg path.order.cycleWire")
        expect(order).to_have_attribute("data-cycle-kind", "after")
        expect(order).to_have_attribute("data-cycle-index", "1")
        expect(order).to_have_attribute("data-source", "元" if total == 1 else "sum")
        expect(order).to_have_attribute("data-target", "元")
        assert order.get_attribute("data-index") is None
        if total == 2:
            # Only one of the identical inputs participates. Exclude downstream edges.
            data = stage.locator('svg path.cycleWire[data-index="0"]')
            expect(data).to_have_attribute("data-cycle-kind", "input")
            expect(data).to_have_attribute("data-cycle-index", "0")
            expect(data).to_have_attribute("data-source", "元")
            expect(data).to_have_attribute("data-target", "sum")
            expect(data.locator("title")).to_contain_text("f64")
        for edge in marked.all():
            expect(edge.locator("title")).to_have_count(1)
            expect(edge.locator("title")).to_contain_text("循環経路" if lang == "ja" else "Cycle path")
            expect(edge).to_have_css("stroke", "rgb(179, 42, 69)")
            assert edge.evaluate("p => getComputedStyle(p).strokeDasharray !== 'none'")
        assert snapshot() == before

    for kind in ("for_loop", "while_loop", "branch", "text_branch", "sequence"):
        page.evaluate("doc => load(doc, '循環の内部')", fixture(kind))
        total = 1 if kind == "while_loop" else 2
        before = snapshot()
        toggle = "loop" if kind.endswith("_loop") else "sequence" if kind == "sequence" else "branch"
        owner.locator("." + toggle + "Expand").click()
        if kind == "sequence":
            owner.locator('.sequencePreview[data-step="0"]').click()
        expect(stage).to_be_visible()
        expect(marked).to_have_count(0)
        view = owner.locator(".loopDiagram, .branchStage")
        offset = view.evaluate("v => {v.scrollTop = 45; return v.scrollTop}")
        assert offset > 0
        page.click("#cyclesOpen")
        expect(page.locator("#cycleRows tr")).to_have_count(total)
        expect(page.locator("#cycleRows tr").first).to_contain_text("計測 @2")
        page.click("#cycleClose")
        expect(page.locator("#cycleDialog")).to_have_count(0)
        assert view.evaluate("v => v.scrollTop") == offset
        for lang in ("ja", "en"):
            expect(page.locator("html")).to_have_attribute("lang", lang)
            inspect()
            page.click("#lang")

        # Version 1 has the same local IDs and connections, minus the back edge.
        if toggle == "branch":
            owner.locator(".branchChoice").select_option(index=1)
        elif toggle == "sequence":
            owner.locator(".sequenceOverview").click()
            owner.locator('.sequencePreview[data-step="1"]').click()
        else:
            page.evaluate("change(() => { defs()[1].graph.nodes[2].after = ['ready']; })")
            expect(marked).to_have_count(0)
            page.click("#undo")
            if not stage.is_visible():
                owner.locator(".loopExpand").click()
        expect(stage.locator('path[data-source="元"][data-target="sum"]')).to_have_count(2)
        expect(marked).to_have_count(0)

    assert not errors, errors
    browser.close()
    print("OK: ja/en inner cycles, exact input and order slots, self-edge, version isolation and undo")
