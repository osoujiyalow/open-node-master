"""Drop palette operations into an expanded branch, step or cleanup, offline."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
    from .region_fixture import fixture, ref
else:
    from bundle_path import DEFAULT_HTML
    from region_fixture import fixture, ref

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def key(v):
    return json.dumps(ref(v), ensure_ascii=False, separators=(",", ":"))


def document(kind, version):
    doc = fixture(kind)
    # Keep just the seed or parameter as output, leaving the right side free.
    body = doc["subgraphs"][version - 1]
    body["output"] = "base"
    body["graph"]["nodes"] = body["graph"]["nodes"][:1]
    doc["layout"]["loopPositions"] = {key(3 - version): {"sum": {"x": 330, "y": 66}}}
    return doc


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="region"]')
    stage = card.locator(".branchDiagram")
    base = stage.locator('.branchBodyNode[data-body-id="base"]')

    def load(doc):
        page.evaluate("doc => load(doc, '領域へ追加 / Region drop')", doc)
        if kind == "sequence":
            card.locator(".sequenceExpand").click()
            step = "0" if version == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{step}"]').click()
        else:
            card.locator(".branchExpand").click()
        expect(base).to_be_visible()
        assert f"処理 @{version}" in base.get_attribute("title")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail(), wire, expandedLoop?.id])")

    def blocked(op="constant"):
        before = snapshot()
        stage.evaluate("""(s,op) => {
            const dataTransfer = new DataTransfer(), r = s.getBoundingClientRect();
            dataTransfer.setData('application/onm', op);
            s.dispatchEvent(new DragEvent('drop', {dataTransfer, bubbles:true, cancelable:true,
                clientX:r.left + r.width*.82, clientY:r.top + r.height*.3}));
        }""", op)
        assert snapshot() == before

    def drop(op, collision=False):
        before = page.evaluate("project")
        page.fill("#search", op)
        source = page.locator(f'#palette button[title~="{op}"]').first
        source.hover()
        # Both points are blank. At x=365 the new card would overlap the base.
        x, y = (365 if collision else 435), 46
        cx, cy = stage.evaluate("""(s,[x,y]) => {
            const r = s.getBoundingClientRect();
            const a = r.left + x*r.width/s.offsetWidth, b = r.top + y*r.height/s.offsetHeight;
            if (document.elementFromPoint(a,b) !== s) throw Error("Expected a blank drop target");
            return [a,b];
        }""", [x, y])
        page.mouse.down()
        page.mouse.move(cx, cy, steps=10)
        page.mouse.move(cx, cy)
        page.mouse.up()
        assert page.evaluate("[scope,frameTrail().length,expandedLoop?.id,undo.length,redo.length]") == [
            0, 0, "region", 1, 0]
        after = page.evaluate("project")
        new = after["subgraphs"][version - 1]["graph"]["nodes"][-1]
        assert new["op"] == ({"constant": 0} if op == "constant" else op) and not new.get("inputs")
        expected = deepcopy(before)
        expected["subgraphs"][version - 1]["graph"]["nodes"].append(new)
        assert {**after, "layout": before["layout"]} == expected
        item = stage.locator(f'.branchBodyNode[data-body-id="{new["id"]}"]')
        expect(item).to_be_visible()
        expect(item).to_be_focused()
        page.keyboard.press("Delete")
        assert page.evaluate("project") == after
        left, top, w, h = item.evaluate("b => [b.offsetLeft,b.offsetTop,b.offsetWidth,b.offsetHeight]")
        positions = deepcopy(before["layout"]["loopPositions"])
        if collision:
            assert top >= base.evaluate("b => b.offsetTop + b.offsetHeight")
        else:
            assert abs(left + w / 2 - x) <= 4 and abs(top + h / 2 - y) <= 4, (left, top, w, h)
            positions[key(version)] = {new["id"]: {"x": left, "y": top}}
        assert after["layout"]["loopPositions"] == positions
        page.click("#undo")
        assert page.evaluate("project") == before
        page.click("#redo")
        assert page.evaluate("project") == after

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, version in (("branch", 1), ("text_branch", 2), ("sequence", 1), ("sequence", 2)):
            original = document(kind, version)
            load(original)
            page.dispatch_event("#search", "compositionstart")
            blocked()
            page.dispatch_event("#search", "compositionend")
            blocked("display")
            stage.locator('.innerOutput[data-body-id="base"]').click()
            assert stage.evaluate("n => n.classList.contains('choosingInnerWire')")
            blocked()
            page.keyboard.press("Escape")
            if lang == "en":
                page.click("#out")
            drop("constant" if lang == "ja" else "add")
            if version == 1:
                load(original)
                drop("add" if lang == "ja" else "constant", collision=True)
            shared = deepcopy(original)
            shared["graph"]["nodes"].append({**deepcopy(shared["graph"]["nodes"][1]), "id": "other"})
            load(shared)
            blocked()

        # ED-001: two drops at the same point have independent IDs and layout entries.
        kind, version = "text_branch", 2
        original = document(kind, version)
        load(original)
        page.evaluate("selected = new Set(['region'])")
        for _ in range(2):
            stage.evaluate("""s => {
                const dataTransfer = new DataTransfer(), r = s.getBoundingClientRect();
                dataTransfer.setData('application/onm', 'constant');
                s.dispatchEvent(new DragEvent('drop', {dataTransfer, bubbles:true, cancelable:true,
                    clientX:r.left + 435*r.width/s.offsetWidth, clientY:r.top + 46*r.height/s.offsetHeight}));
            }""")
        expect(stage.locator(".branchBodyNode")).to_have_count(3)
        after = page.evaluate("project")
        rows = after["subgraphs"][1]["graph"]["nodes"]
        assert len({n["id"] for n in rows}) == 3
        ids = {n["id"] for n in rows[1:]}
        layout = after["layout"]["onm3"][key(2)]
        assert set(layout) == ids and len({(p["x"], p["y"]) for p in layout.values()}) == 2
        assert stage.evaluate("""s => {
            const boxes = [...s.querySelectorAll(".branchBodyNode")].map(n => n.getBoundingClientRect());
            return boxes.every((a,i) => boxes.slice(i+1).every(b =>
                a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top));
        }""")
        with page.expect_download() as download:
            page.click("#save")
        saved = json.loads(download.value.path().read_bytes())
        assert saved["layout"]["onm3"][key(2)] == layout
        page.click("#undo")
        page.click("#undo")
        assert page.evaluate("project") == original
        load(saved)
        expect(stage.locator(".branchBodyNode")).to_have_count(3)
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 10}

    assert not errors, errors
    browser.close()
    print("OK: ja/en branch, step and cleanup drops, zoom, fallback, undo, IME, wire, unsupported and shared")
