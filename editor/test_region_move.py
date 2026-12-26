"""Reposition one private region child on the parent diagram, offline."""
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


def key(version):
    return json.dumps(ref(version), ensure_ascii=False, separators=(",", ":"))


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="region"]')
    item = card.locator('.branchDiagram > .branchBodyNode[data-body-id="sum"]')
    reset = card.locator(".loopResetLayout")

    def expand():
        toggle = card.locator(".loopExpand")
        if toggle.get_attribute("aria-expanded") != "true":
            toggle.click()
        if kind == "sequence" and not item.is_visible():
            step = "0" if version == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{step}"]').click()
        # Use the wired selector. The order of text keys can change during save.
        expect(item).to_be_visible()
        assert f"処理 @{version}" in item.get_attribute("title")

    def load(doc):
        page.evaluate("doc => load(doc, '領域内移動 / Region move')", doc)
        page.evaluate("selected = new Set(['region'])")
        expand()

    def position():
        return item.evaluate("b => [parseFloat(b.style.left), parseFloat(b.style.top)]")

    def snapshot():
        return page.evaluate("str([project, scope, wire, frameTrail(), undo, redo, dirty])")

    def drag(cancel=False):
        item.hover()
        box = item.bounding_box()
        x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
        page.mouse.down()
        page.mouse.move(x - 18 * page.evaluate("scale"), y, steps=6)
        expect(page.locator(".innerMovePreview")).to_be_visible()
        if cancel:
            page.keyboard.press("Escape")
        page.mouse.up()
        expect(page.locator(".innerMovePreview")).to_have_count(0)

    def guard_delete():
        before = snapshot()
        page.keyboard.press("Delete")
        assert snapshot() == before

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, version in (("branch", 1), ("text_branch", 2), ("sequence", 1), ("sequence", 2)):
            original = fixture(kind)
            original["layout"] = {
                "onm3": {key(version): {"sum": {"x": 340, "y": 78}}},
                "loopPositions": {key(3 - version): {"sum": {"x": 320, "y": 60}}},
            }
            load(original)
            x, y = position()
            expect(reset).to_be_hidden()
            before = snapshot()
            drag(cancel=True)
            assert snapshot() == before and position() == [x, y]

            dx = 4 if lang == "ja" else -4
            item.press("Alt+ArrowRight" if dx > 0 else "Alt+ArrowLeft")
            expect(item).to_be_focused()
            assert position() == [x + dx, y]
            nudged = deepcopy(original)
            nudged["layout"]["loopPositions"][key(version)] = {"sum": {"x": x + dx, "y": y}}
            assert page.evaluate("project") == nudged
            guard_delete()
            expect(reset).to_have_text("自動配置" if lang == "ja" else "Auto layout")
            before = snapshot()
            page.dispatch_event("#search", "compositionstart")
            item.press("Alt+ArrowUp")
            reset.evaluate("b => b.click()")
            page.dispatch_event("#search", "compositionend")
            assert snapshot() == before

            drag()
            a, b = position()
            assert abs(a - (x + dx - 18)) < 2 and b == y, (x, y, a, b)
            moved = deepcopy(nudged)
            moved["layout"]["loopPositions"][key(version)]["sum"]["x"] = a
            assert page.evaluate("project") == moved
            assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 2, 0, True]
            guard_delete()
            reset.click()
            expect(reset).to_be_hidden()
            assert position() == [x, y] and page.evaluate("project") == original
            for action, state in (("undo", moved), ("undo", nudged), ("undo", original),
                                  ("redo", nudged), ("redo", moved)):
                page.click("#" + action)
                assert page.evaluate("project") == state
            expand()
            assert position() == [a, b]

            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            assert json.loads(data)["layout"] == moved["layout"]
            page.set_input_files("#file", {"name": "配置.onm", "mimeType": "application/json", "buffer": data})
            page.wait_for_function("name === '配置' && !job")
            expand()
            assert position() == [a, b]

            shared = deepcopy(moved)
            shared["graph"]["nodes"].append({**deepcopy(shared["graph"]["nodes"][1]), "id": "other"})
            load(shared)
            before = snapshot()
            expect(reset).to_be_hidden()
            item.press("Alt+ArrowUp")
            assert snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en region keyboard and drag moves, IME, Delete, reset by version, undo, save and sharing")
