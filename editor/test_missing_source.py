"""Unresolved diagram sources, empty slots, active scope and repair in offline Chromium."""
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

project = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "入力", "op": {"constant": 7}},
        {"id": "差", "op": "subtract", "inputs": ["入力", "測定値"]},
        {"id": "result", "op": "display", "inputs": ["差"]},
    ]},
    "subgraphs": [], "layout": {},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    invalid = page.locator('#nodes .pin[aria-invalid="true"]')
    marked = page.locator("#nodes .pin.missingSource")
    stubs = page.locator("#wires path.missingSource")

    def pin(target, index):
        return page.locator(f'#nodes .node[data-id="{target}"] > .pin[data-index="{index}"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def clear():
        assert not (invalid.count() or marked.count() or stubs.count())

    def broken(target, index, source):
        assert invalid.count() == marked.count() == stubs.count() == 1
        field = pin(target, index)
        expect(field).to_have_attribute("aria-invalid", "true")
        assert field.evaluate("p => p.classList.contains('missingSource')")
        description = field.evaluate("p => [p.title, p.getAttribute('aria-label')].join(' ')")
        assert source in description, description
        expect(stubs).to_have_attribute("data-target", target)
        expect(stubs).to_have_attribute("data-index", str(index))
        # Validate the actual broken line, including its registration with the pin after zoom.
        assert stubs.evaluate("""(edge, field) => {
            const style = getComputedStyle(edge), length = edge.getTotalLength();
            if (style.strokeDasharray === "none" || style.stroke === "none" ||
                !(length > 0 && length < 100)) return false;
            const box = field.getBoundingClientRect();
            return [0, length].some(d => {
                const p = edge.getPointAtLength(d).matrixTransform(edge.getScreenCTM());
                return p.x >= box.left && p.x <= box.right && p.y >= box.top && p.y <= box.bottom;
            });
        }""", field.element_handle()), stubs.get_attribute("d")
        return description

    page.evaluate("p => load(p, '欠落')", project)
    before = snapshot()
    ja = broken("差", 1, "測定値")
    page.click("#lang")
    page.click("#in")
    en = broken("差", 1, "測定値")
    assert en != ja and snapshot() == before
    missing = pin("差", 1)
    missing.click(button="right")
    assert not page.locator('#menu [data-action="source"], #menu [data-action="route"]').count()
    page.click('#menu [data-action="disconnect"]')
    clear()
    assert page.evaluate('node("差").inputs') == ["入力"]
    page.click("#undo")
    broken("差", 1, "測定値")
    assert page.evaluate("project") == project

    # A composing click must not replace the unresolved ID, even with a wire armed.
    page.click('#nodes [data-id="入力"] > .pin.out')
    assert page.evaluate("wire") == "入力"
    before = snapshot()
    search = page.locator("#search")
    search.dispatch_event("compositionstart")
    missing.dispatch_event("pointerdown", {"button": 0})
    missing.dispatch_event("pointerup", {"button": 0})
    missing.dispatch_event("contextmenu", {"button": 2})
    expect(page.locator("#menu")).to_be_hidden()
    assert snapshot() == before
    search.dispatch_event("compositionend")
    missing.click()
    clear()
    assert page.evaluate('node("差").inputs') == ["入力", "入力"]
    assert page.locator('#wires path[data-source="入力"][data-target="差"]').count() == 2
    page.click("#undo")
    broken("差", 1, "測定値")
    page.click("#redo")
    clear()
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs") == {"result": 0}

    # Neither graph may resolve IDs against the other one. An empty slot is intentional.
    project["subgraphs"] = [{
        "id": "計測", "version": 1, "output": "和", "graph": {"nodes": [
            {"id": "測定値", "op": {"constant": 5}},
            {"id": "和", "op": "add", "inputs": ["", "入力"]},
        ]},
    }]
    page.evaluate("p => load(p, '範囲')", project)
    broken("差", 1, "測定値")
    page.select_option("#where", index=1)
    broken("和", 1, "入力")
    assert pin("和", 0).get_attribute("aria-invalid") != "true"
    assert page.evaluate("project") == project
    page.click('#nodes [data-id="測定値"] > .pin.out')
    pin("和", 1).click()
    clear()
    assert page.evaluate('node("和").inputs') == ["", "測定値"]
    page.click("#undo")
    broken("和", 1, "入力")
    page.select_option("#where", index=0)
    broken("差", 1, "測定値")
    assert page.evaluate("project") == project
    assert not errors, errors
    browser.close()
    print("OK: missing sources, scope, IME, repair, zoom, undo and redo")
