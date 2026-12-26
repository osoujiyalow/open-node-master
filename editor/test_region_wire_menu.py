"""Debug an expanded region by right-clicking its data wires in offline Chromium."""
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
        "for_loop": ({"body": new}, ["測定値", "測定値"]),
        "while_loop": ({"body": new, "max_iterations": 3}, ["測定値"]),
        "branch": ({"when_true": new, "when_false": old}, ["flag"]),
        "text_branch": ({"arms": {"開始": new, "停止": old}, "default": old}, ["key"]),
        "sequence": ({"steps": [new, old]}, ["測定値"]),
    }[kind]

    def body(ref):
        nodes = [
            {"id": "測定値", "op": {"constant": 2}},
            {"id": "ready", "op": {"constant": True}},
            {"id": "sum", "op": "add", "inputs": ["測定値", "測定値"]},
            {"id": "draft", "op": "add", "inputs": ["未検出", ""], "after": ["ready"]},
        ]
        if kind.endswith("_loop") or kind == "sequence":
            nodes[0]["op"] = {"param": {"index": 0, "ty": "number"}}
        if kind.endswith("_loop"):
            nodes.append({"id": "i", "op": {"param": {"index": 1, "ty": "number"}}})
        stop = {"stop": "ready"} if kind == "while_loop" else {}
        return {**ref, **stop, "graph": {"nodes": nodes}, "output": "sum"}

    return {"schema_version": 2, "layout": {}, "subgraphs": [body(old), body(new)],
            "graph": {"nodes": [
                {"id": "測定値", "op": {"constant": 2}},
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
    edge = stage.locator('svg path[data-target="sum"][data-index="0"]')
    menu = page.locator("#menu")
    probe = menu.locator('[data-action="probe"][data-wire-source="測定値"]')
    stop = menu.locator('[data-action="breakpoint"][data-wire-source="測定値"]')
    key = page.evaluate("debugKey({id:'計測',version:2},'測定値')")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def screen(path):
        # The debugger can refit the diagram. Sample the rendered SVG on each click.
        return path.evaluate("""p => {
            const q = p.getPointAtLength(p.getTotalLength() * .28).matrixTransform(p.getScreenCTM());
            if (!p.parentElement.parentElement.contains(document.elementFromPoint(q.x,q.y)))
                throw Error("Point outside the visible region");
            return [q.x, q.y];
        }""")

    def open_wire(version=2):
        page.mouse.click(*screen(edge), button="right")
        expect(menu).to_be_visible()
        assert f"計測 @{version}" in menu.get_attribute("aria-label")
        expect(menu.locator("[data-wire-source]")).to_have_count(2)

    def marks(probes, breaks):
        assert page.evaluate("[[...dbg.probes.keys()],[...dbg.breaks.keys()]]") == [probes, breaks]
        assert snapshot() == before

    for kind in ("for_loop", "while_loop", "branch", "text_branch", "sequence"):
        page.evaluate("doc => load(doc, '内部配線')", fixture(kind))
        before = snapshot()
        toggle = "loop" if kind.endswith("_loop") else "sequence" if kind == "sequence" else "branch"
        owner.locator("." + toggle + "Expand").click()
        if kind == "sequence":
            owner.locator('.sequencePreview[data-step="0"]').click()
        expect(stage).to_be_visible()
        search = page.locator("#search")
        search.dispatch_event("compositionstart")
        x, y = screen(edge)
        edge.dispatch_event("contextmenu", {"button": 2, "clientX": x, "clientY": y})
        expect(menu).to_be_hidden()
        search.dispatch_event("compositionend")
        for selector in ("svg path.order", "svg path.missingSource"):
            page.mouse.click(*screen(stage.locator(selector)), button="right")
            expect(menu).to_be_hidden()
        marks([], [])

        # Both input slots share a source. Neither the parent nor version 1 should be marked.
        open_wire()
        expect(probe).to_contain_text("プローブ")
        expect(stop).to_contain_text("ブレークポイント")
        expect(probe).to_have_attribute("aria-checked", "false")
        probe.click()
        marks([key], [])
        page.click("#lang")
        page.click("#out")
        open_wire()
        expect(probe).to_contain_text("Remove probe")
        expect(stop).to_contain_text("Set breakpoint")
        expect(probe).to_have_attribute("aria-checked", "true")
        stop.click()
        marks([key], [key])
        open_wire()
        expect(stop).to_have_attribute("aria-checked", "true")
        page.keyboard.press("Escape")
        if toggle == "branch":
            owner.locator(".branchChoice").select_option(index=1)
        elif toggle == "sequence":
            owner.locator(".sequenceOverview").click()
            owner.locator('.sequencePreview[data-step="1"]').click()
        if toggle != "loop":
            open_wire(1)
            for action in (probe, stop):
                expect(action).to_have_attribute("aria-checked", "false")
        else:
            open_wire()
        marks([key], [key])

        # Rewiring both slots must invalidate a retained menu button.
        stale = probe.element_handle()
        page.evaluate("""idx => change(() => {
            defs()[idx].graph.nodes[2].inputs = ["ready", "ready"];
        })""", 1 if toggle == "loop" else 0)
        after = page.evaluate("str([project, undo, redo, dirty, scope, [...dbg.probes.keys()]])")
        stale.evaluate("b => b.click()")
        assert page.evaluate("str([project, undo, redo, dirty, scope, [...dbg.probes.keys()]])") == after
        page.click("#lang")

    assert not errors, errors
    browser.close()
    print("OK: expanded wire menus in five regions, ja/en, version isolation, IME and stale actions")
