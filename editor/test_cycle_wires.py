"""Use the offline worker's exact cycle edges and distinguish versioned graphs."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def definition(version, self_loop):
    item = {"id": "元", "op": {"constant": 1}}
    if self_loop:
        item["after"] = ["元"]
    return {"id": "計測", "version": version, "output": "元", "graph": {"nodes": [item]}}


doc = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "a", "op": "display", "inputs": ["元"]},
        {"id": "元", "op": {"constant": 1}, "after": ["seed", "sum"]},
        {"id": "sum", "op": "add", "inputs": ["元", "元"]},
        {"id": "seed", "op": {"constant": 2}},
        {"id": "z", "op": "display", "inputs": ["z"]},
    ]},
    "subgraphs": [definition(1, False), definition(2, True)],
    "layout": {},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("doc => load(doc, '循環経路の確認')", doc)
    rows = page.locator("#cycleRows tr")
    dialog = page.locator("#cycleDialog")
    wires = page.locator("#wires path.cycleWire")
    pins = page.locator("#nodes .pin.cycleWire")
    inlet = page.locator('#nodes .node[data-id="sum"] > .pin[data-index="0"]')
    data = page.locator('#wires path[data-source="元"][data-target="sum"][data-index="0"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def inspect():
        page.click("#cyclesOpen")
        expect(rows).to_have_count(3)
        assert snapshot() == before

    def clear():
        expect(wires).to_have_count(0)
        expect(pins).to_have_count(0)
        expect(page.locator('#nodes .pin[aria-invalid="true"]')).to_have_count(0)

    def verify_main(language):
        # Only the first of two identical sources participates. Neither the
        # blocked display nor a separate unreported cycle should be colored.
        expect(wires).to_have_count(2)
        expect(pins).to_have_count(1)
        expect(data).to_have_attribute("data-cycle-kind", "input")
        expect(data).to_have_attribute("data-cycle-index", "0")
        expect(inlet).to_have_attribute("aria-invalid", "true")
        after = page.locator("#wires path.order.cycleWire")
        expect(after).to_have_count(1)
        expect(after).to_have_attribute("data-cycle-kind", "after")
        expect(after).to_have_attribute("data-cycle-index", "1")
        assert after.evaluate("""edge => {
          const matrix = edge.getScreenCTM(), length = edge.getTotalLength();
          const boxes = ['sum','元'].map(id =>
            document.querySelector('#nodes [data-id="' + id + '"]').getBoundingClientRect());
          for (let d = 1; d < length; d++) {
            const p = edge.getPointAtLength(d).matrixTransform(matrix);
            if (boxes.some(r => p.x > r.left + .1 && p.x < r.right - .1 &&
                         p.y > r.top + .1 && p.y < r.bottom - .1)) return false;
          }
          return true;
        }"""), after.get_attribute("d")
        for path in (after, data):
            expect(path).to_have_css("stroke", "rgb(179, 42, 69)")
            assert path.evaluate("e => getComputedStyle(e).strokeDasharray !== 'none'")
        title = inlet.get_attribute("title")
        assert ("循環" if language == "ja" else "cycle") in title.lower(), title
        assert "f64" in title and "元" in title
        assert snapshot() == before

    clear()
    before = snapshot()
    original_color = data.evaluate("e => getComputedStyle(e).stroke")
    inspect()
    expect(rows.first).to_contain_text("入力 1")
    expect(rows.nth(1)).to_contain_text("先行 2")
    page.click("#cycleClose")
    dialog.wait_for(state="detached")
    verify_main("ja")
    page.click("#in")
    verify_main("ja")
    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    verify_main("en")

    # Same local ID in both versions. A self-order edge is not data wiring.
    page.select_option("#where", index=1)
    clear()
    page.select_option("#where", index=2)
    expect(wires).to_have_count(1)
    expect(wires).to_have_attribute("data-cycle-kind", "after")
    expect(wires).to_have_attribute("data-cycle-index", "0")
    expect(pins).to_have_count(0)
    # A straight vertical path would be entirely covered by its own card.
    box = page.locator('#nodes .node[data-id="元"]').bounding_box()
    route = wires.bounding_box()
    assert route["x"] + route["width"] > box["x"] + box["width"]
    expect(wires.locator("title")).to_contain_text("Run after 1")
    inspect()
    expect(rows.first).to_contain_text("Input 1")
    expect(rows.nth(1)).to_contain_text("Run after 2")
    rows.first.locator("button").click()
    dialog.wait_for(state="detached")
    assert page.evaluate("[scope, [...selected]]") == [0, ["sum"]]
    verify_main("en")

    # Changes invalidate the whole snapshot. Undo never revives a stale path.
    page.evaluate("change(() => { node('元').after = ['seed']; })")
    clear()
    expect(data).to_have_css("stroke", original_color)
    page.click("#undo")
    clear()
    assert page.evaluate("project") == doc
    before = snapshot()
    inspect()
    page.keyboard.press("Escape")
    dialog.wait_for(state="detached")
    verify_main("en")
    page.click("#redo")
    clear()
    page.click("#undo")
    before = snapshot()
    inspect()
    page.click("#cycleClose")
    dialog.wait_for(state="detached")
    verify_main("en")
    page.evaluate("doc => load(doc, '別のファイル')", doc)
    clear()
    # Reject stale rows, including highlights already drawn for this snapshot.
    before = snapshot()
    inspect()
    page.evaluate("node('元').after = []")
    rows.first.locator("button").click()
    expect(page.locator("#cycleError")).to_contain_text("graph changed")
    clear()
    page.keyboard.press("Escape")
    dialog.wait_for(state="detached")
    assert page.evaluate("!job && !result")
    assert not errors, errors
    browser.close()
    print("OK: ja/en cycle wires, exact slots, scope/version, redraw, undo, redo and reload")
