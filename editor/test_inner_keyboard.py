"""Keyboard positioning and scoped automatic-layout reset inside a loop."""
from copy import deepcopy
import json
from pathlib import Path
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
key = '{"id":"step","version":1}'
other = '{"id":"step","version":2}'


def document(kind):
    doc = json.loads((root / "examples/early_exit.onm").read_text(encoding="utf-8"))
    doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                             if n["id"] in ("count", "seed", "loop", "final")]
    if kind == "while":
        loop = doc["graph"]["nodes"][2]
        loop["op"] = {"while_loop": {"body": {"id": "step", "version": 1}, "max_iterations": 5}}
        loop["inputs"] = ["seed"]
    second = deepcopy(doc["subgraphs"][0])
    second["version"] = 2
    doc["subgraphs"].append(second)
    doc["layout"] = {
        "onm3": {key: {"next": {"x": 340, "y": 78}}},
        "loopPositions": {other: {"next": {"x": 134, "y": 60}}},
    }
    return doc


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes [data-id="loop"]')
    toggle = owner.locator(".loopExpand")
    item = owner.locator('.loopBodyNode[data-body-id="next"]')
    reset = owner.locator(".loopResetLayout")

    def expand():
        if toggle.get_attribute("aria-expanded") != "true":
            toggle.click()
        expect(item).to_be_visible()

    def position():
        return item.evaluate("b => [parseFloat(b.style.left), parseFloat(b.style.top)]")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def move(arrow, dx, dy):
        x, y = position()
        page.keyboard.press("Alt+" + arrow)
        expect(item).to_be_focused()
        assert position() == [x + dx, y + dy], (arrow, position())
        assert page.evaluate("scope") == 0

    def blocked():
        before = snapshot()
        item.focus()
        page.keyboard.press("Alt+ArrowUp")
        if reset.count():
            reset.evaluate("b => b.click()")
        assert snapshot() == before

    labels = set()
    for lang, kind in [("ja", "for"), ("en", "while")]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        original = document(kind)
        page.evaluate("doc => load(doc, '配置 / Layout')", original)
        expand()
        expect(reset).not_to_be_visible()
        x, y = position()
        if kind == "while":
            page.click("#out")
        item.focus()
        move("ArrowUp", 0, -4)
        move("ArrowRight", 4, 0)
        move("ArrowDown", 0, 4)
        move("ArrowLeft", -4, 0)
        move("ArrowUp", 0, -4)
        moved = page.evaluate("project")
        assert moved["layout"]["loopPositions"][key]["next"] == {"x": x, "y": y - 4}
        assert moved["layout"]["loopPositions"][other] == original["layout"]["loopPositions"][other]
        assert {**moved, "layout": original["layout"]} == original
        expect(reset).to_be_visible()
        labels.add(reset.inner_text())

        page.dispatch_event("#search", "compositionstart")
        assert page.evaluate("composing")
        blocked()
        page.dispatch_event("#search", "compositionend")
        assert not page.evaluate("composing")

        owner.locator('.innerOutput[data-body-id="one"]').click()
        assert owner.evaluate("n => n.classList.contains('choosingInnerWire')")
        blocked()
        page.keyboard.press("Escape")
        assert not owner.evaluate("n => n.classList.contains('choosingInnerWire')")

        page.locator('#nodes [data-id="seed"] .pin.out').click()
        assert page.evaluate("wire") == "seed"
        blocked()
        page.keyboard.press("Escape")
        assert page.evaluate("wire") is None

        page.click("#undo")
        expand()
        assert position() == [x, y]
        page.click("#redo")
        expand()
        assert page.evaluate("project") == moved
        assert position() == [x, y - 4]
        n = page.evaluate("undo.length")
        reset.click()
        expect(reset).not_to_be_visible()
        assert page.evaluate("project") == original
        assert page.evaluate("undo.length") == n + 1
        assert position() == [x, y]
        page.click("#undo")
        expand()
        expect(reset).to_be_visible()
        assert page.evaluate("project") == moved
        assert position() == [x, y - 4]
        page.click("#redo")
        expand()
        expect(reset).not_to_be_visible()
        assert page.evaluate("project") == original
        assert position() == [x, y]

    large = document("for")
    large["subgraphs"][0]["graph"]["nodes"].extend(
        {"id": f"extra{i}", "op": {"constant": i}} for i in range(30))
    page.evaluate("doc => load(doc, 'Large')", large)
    expand()
    item.evaluate("""b => {
        b.focus({preventScroll:true});
        b.closest('.loopDiagram').scrollTop = b.offsetTop - 4;
    }""")
    for i in range(4):
        move("ArrowUp", 0, -4)
    assert item.evaluate("""b => b.getBoundingClientRect().top >=
        b.closest('.loopDiagram').getBoundingClientRect().top""")
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en Alt+arrows, focus, IME and wire guards, layout reset by version, undo/redo")
