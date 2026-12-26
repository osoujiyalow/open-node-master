"""Open the local palette on blank space inside an expanded frame, offline."""
from copy import deepcopy
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
    from .region_fixture import fixture
else:
    from bundle_path import DEFAULT_HTML
    from region_fixture import fixture

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    example = page.evaluate("project")
    menu = page.locator("#menu")
    palette = menu.locator("#diagramPalette[data-region]")
    search = palette.locator("#diagramSearch")
    results = palette.locator("#diagramResults")

    def document():
        if kind == "loop":
            doc = deepcopy(example)
            parent = doc["graph"]["nodes"]
            doc["graph"]["nodes"] = [n for n in parent if n["id"] in ("count", "seed", "loop", "final")]
            if lang == "en":
                owner = doc["graph"]["nodes"][2]
                owner["op"] = {"while_loop": {"body": owner["op"]["for_loop"]["body"], "max_iterations": 5}}
                owner["inputs"] = ["seed"]
            return doc
        doc = fixture(kind)
        body = doc["subgraphs"][version - 1]
        body["output"] = "base"
        body["graph"]["nodes"] = body["graph"]["nodes"][:1]
        return doc

    def load(doc):
        page.evaluate("doc => load(doc, '枠内パレット / Region palette')", doc)
        page.evaluate("id => { selected = new Set([id]); }", owner_id)
        card.locator(".loopExpand").click()
        if kind == "sequence":
            step = "0" if version == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{step}"]').click()
        expect(stage).to_be_visible()
        if lang == "en":
            page.click("#out")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail(), wire, expandedLoop?.id])")

    def hit(op):
        return results.locator(f'[data-palette-key="{op}"]')

    def right_click():
        cx, cy = stage.evaluate("""(s, [x,y]) => {
            const r = s.getBoundingClientRect();
            const a = r.left + x*r.width/s.offsetWidth, b = r.top + y*r.height/s.offsetHeight;
            if (document.elementFromPoint(a,b) !== s) throw Error("Expected blank diagram space");
            return [a,b];
        }""", [x, y])
        page.mouse.click(cx, cy, button="right")

    def open_palette():
        right_click()
        expect(palette).to_be_visible()
        expect(search).to_be_focused()
        expect(hit("constant")).to_have_accessible_name("定数" if lang == "ja" else "Constant")
        expect(hit("add")).to_have_count(1)
        expect(menu.locator("[data-action], [data-draw-loop], [data-palette-key=for_loop], "
                            "[data-palette-key=while_loop], [data-palette-key=display]")).to_have_count(0)

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, version in (("loop", 1), ("branch", 1), ("text_branch", 2), ("sequence", 1), ("sequence", 2)):
            owner_id = "loop" if kind == "loop" else "region"
            card = page.locator(f'#nodes .node[data-id="{owner_id}"]')
            stage = card.locator(".loopDiagramStage" if kind == "loop" else ".branchDiagram")
            x, y = (290 if kind == "loop" else 435), 46
            original = document()
            load(original)
            before = snapshot()
            page.dispatch_event("#search", "compositionstart")
            right_click()
            expect(menu).to_be_hidden()
            page.dispatch_event("#search", "compositionend")
            open_palette()
            search.fill("for_loop")
            expect(results.locator("[data-palette-key]")).to_have_count(0)
            if lang == "en":
                search.fill("add")
                search.press("ArrowDown")
                page.keyboard.down("Control")
                page.keyboard.up("Control")
                expect(palette).to_be_visible()
            page.keyboard.press("Escape")
            expect(menu).to_be_hidden()
            page.keyboard.press("Delete")
            assert snapshot() == before, "Escape must not pass Delete to the parent"

            open_palette()
            op, query = ("constant", "定数") if lang == "ja" else ("add", "ＡＤＤ")
            search.dispatch_event("compositionstart")
            search.fill(query)
            search.press("Enter")
            expect(palette).to_be_visible()
            assert snapshot() == before
            search.dispatch_event("compositionend", {"data": query})
            if lang == "ja":
                search.press("ArrowDown")
                expect(hit(op)).to_be_focused()
                page.keyboard.press("Enter")
            else:
                hit(op).click()
            expect(menu).to_be_hidden()
            assert page.evaluate("[scope, frameTrail().length, expandedLoop?.id, undo.length, redo.length]") == [
                0, 0, owner_id, 1, 0]
            after = page.evaluate("project")
            added = after["subgraphs"][version - 1]["graph"]["nodes"][-1]
            assert added["op"] == ({"constant": 0} if op == "constant" else op) and not added.get("inputs")
            expected = deepcopy(original)
            expected["subgraphs"][version - 1]["graph"]["nodes"].append(added)
            assert {**after, "layout": original["layout"]} == expected
            item = stage.locator(f':is(.loopBodyNode,.branchBodyNode)[data-body-id="{added["id"]}"]')
            a, b = item.evaluate("n => [n.offsetLeft + n.offsetWidth/2, n.offsetTop + n.offsetHeight/2]")
            assert abs(a - x) <= 4 and abs(b - y) <= 4, (x, y, a, b)
            page.click("#undo")
            assert page.evaluate("project") == original
            page.click("#redo")
            assert page.evaluate("project") == after

            if kind == "branch":
                load(original)
                open_palette()
                hit("add").evaluate("b => window.oldRegionChoice = b")
                # Switch previews without a pointerdown that could dismiss the open menu.
                card.locator(".branchChoice").select_option(index=1)
                expect(stage.locator('[data-body-id="sum"].branchBodyNode')).to_be_visible()
                before = snapshot()
                page.evaluate("window.oldRegionChoice.click()")
                assert snapshot() == before
                page.keyboard.press("Escape")

            if kind == "loop":
                empty = deepcopy(original)
                empty["subgraphs"][0]["graph"]["nodes"] = []
                page.evaluate("doc => load(doc, '空のループ / Empty loop')", empty)
                card.locator(".loopExpand").click()
                card.locator(".loopDiagramEmpty").click(button="right")
                expect(search).to_be_focused()
                hit("constant").click()
                expect(stage.locator(".loopBodyNode")).to_have_count(1)
                page.click("#undo")
                assert page.evaluate("project") == empty
            else:
                load(original)
                card.locator(".branchStage").click(position={"x": 4, "y": 22}, button="right")
                expect(search).to_be_focused()
                page.keyboard.press("Escape")
                assert page.evaluate("project") == original
                empty = deepcopy(original)
                empty["subgraphs"][version - 1]["graph"]["nodes"] = []
                page.evaluate("doc => load(doc, '空の領域 / Empty region')", empty)
                card.locator(".loopExpand").click()
                if kind == "sequence":
                    step = "0" if version == 1 else "cleanup"
                    card.locator(f'.sequencePreview[data-step="{step}"]').click()
                card.locator(".branchMissing").click(button="right")
                expect(search).to_be_focused()
                hit("constant").click()
                expect(stage.locator(".branchBodyNode")).to_have_count(1)
                page.click("#undo")
                assert page.evaluate("project") == empty

            shared = deepcopy(original)
            parent = shared["graph"]["nodes"]
            owner = next(n for n in parent if n["id"] == owner_id)
            parent.append({**deepcopy(owner), "id": "other"})
            load(shared)
            before = snapshot()
            right_click()
            expect(menu).to_be_hidden()
            assert snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en local frame palettes, search, IME, cancel, placement, undo, sharing and stale version")
