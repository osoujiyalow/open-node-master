"""Check type hints, terminal and SVG styles and debugger overlays offline."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
values = {
    "n": 12.5,
    "i": {"dtype": "u8", "value": "12"},
    "flag": True,
    "txt": "温度あ",
    "samples": [1, 2, 3],
    "vector": {"dtype": "u8", "values": ["1", "2"]},
}
nodes = [{"id": key, "op": {"constant": value}} for key, value in values.items()]
nodes.extend([
    {"id": "mask", "op": {"bool_tensor": {"shape": ["2"], "values": [True, False]}}},
    {"id": "tensor", "op": {"reshape": {"shape": ["1", "2"]}}, "inputs": ["vector"]},
])
nodes += [{"id": "show_" + n["id"], "op": "display", "inputs": [n["id"]]} for n in nodes]
nodes[-1]["after"] = ["flag"]
document = {"schema_version": 2, "graph": {"nodes": nodes}, "subgraphs": [], "layout": {}}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("doc => load(doc, '配線の型')", document)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def edge(key):
        return page.locator(f'#wires path[data-source="{key}"][data-target="show_{key}"]')

    def pin(key):
        return page.locator(f'#nodes .node[data-id="{key}"] > .pin.out')

    def inlet(key):
        return page.locator(f'#nodes .node[data-id="show_{key}"] > .pin[data-index="0"]')

    def style(element):
        return element.evaluate("""e => {
          const s = getComputedStyle(e);
          return [s.stroke, parseFloat(s.strokeWidth), s.strokeDasharray];
        }""")

    def diagram():
        colors = {}
        hints = {}
        for key, kind in (("n", "number"), ("i", "number"), ("flag", "bool"),
                          ("txt", "text"), ("samples", "number"), ("vector", "number"),
                          ("tensor", "number"), ("mask", "bool")):
            line = edge(key)
            color, width, dash = style(line)
            array = key in ("samples", "vector", "tensor", "mask")
            assert width == (4.5 if array else 2.5) and dash == "none", (key, width, dash)
            assert colors.setdefault(kind, color) == color, (kind, color)
            for item in (line, pin(key), inlet(key)):
                expect(item).to_have_attribute("data-wire-kind", kind)
                assert item.get_attribute("data-wire-array") == ("true" if array else None), key
            for item in (pin(key), inlet(key)):
                assert item.evaluate("e => getComputedStyle(e).backgroundColor") == color, key
            hints[key] = pin(key).get_attribute("title")
        assert len(set(colors.values())) == 3
        order = page.locator("#wires path.order")
        expect(order).to_have_count(1)
        assert order.get_attribute("data-wire-kind") is None and style(order)[2] != "none"
        return colors, hints

    before = snapshot()
    colors, japanese = diagram()
    assert "数値配列 (u8)" in japanese["tensor"] and "真偽値配列" in japanese["mask"]
    assert "文字列" in japanese["txt"]
    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    english_colors, english = diagram()
    assert english_colors == colors
    assert all(english[key] != japanese[key] for key in english)
    assert "Numeric array (u8)" in english["tensor"] and "Boolean array" in english["mask"]
    assert "Text" in english["txt"]
    assert english["mask"] == pin("mask").get_attribute("aria-label")
    # A preview must remain visually distinct from a connected terminal.
    pin("txt").click()
    page.mouse.move(660, 350)
    preview = page.locator("#wires path.preview")
    expect(preview).to_have_count(1)
    assert preview.get_attribute("data-wire-kind") is None and style(preview)[2] != "none"
    page.keyboard.press("Escape")
    assert snapshot() == before

    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs.show_txt") == "温度あ"
    expect(page.locator("#wires path.flow")).to_have_count(9)
    assert style(edge("samples"))[2] != "none"
    page.click("#debugToggle")
    page.click("#debugStart")
    page.wait_for_function("dbg.state === 'paused'")
    page.click("#debugContinue")
    page.wait_for_function("dbg.state === 'done'")
    expect(page.locator("#wires path.debugEdge")).to_have_count(9)
    for key in ("flag", "samples", "txt"):
        line = edge(key)
        expect(line).to_have_attribute("data-transfers", "1")
        assert style(line)[:2] == ["rgb(7, 138, 119)", 3.5]
        assert "Transfers 1" in inlet(key).get_attribute("title")
    page.click("#lang")
    assert "通過回数 1" in inlet("samples").get_attribute("title")
    page.click("#debugToggle")
    assert diagram() == (colors, japanese)
    assert snapshot() == before

    # Drafts with a missing operand or a cycle have no inferred result.
    # A bad source must not suppress valid siblings or create stale colors.
    page.evaluate("""() => {
      change(() => {
        node('txt').op = 'add';
        node('txt').inputs = ['n'];
        node('flag').op = 'add';
        node('flag').inputs = ['flag', 'i'];
      });
    }""")
    for key in ("txt", "flag"):
        for item in (pin(key), edge(key), inlet(key)):
            expect(item).to_have_attribute("data-wire-kind", "unknown")
        assert style(edge(key))[0] == "rgb(102, 123, 143)"
    expect(edge("n")).to_have_attribute("data-wire-kind", "number")
    page.click("#undo")
    assert diagram() == (colors, japanese)
    assert page.evaluate("project") == document
    # Duplicate producer IDs cannot be distinguished, even if a consumer
    # happens to reference the ID of the first numeric node.
    # Schedule the redraw so the assertion times out if layout ever stalls.
    page.evaluate("""() => setTimeout(() => {
      project.graph.nodes.push({id:'n', op:{constant:'名前'}});
      draw();
    }, 0)""")
    expect(edge("n")).to_have_attribute("data-wire-kind", "unknown")
    expect(inlet("n")).to_have_attribute("data-wire-kind", "unknown")
    expect(edge("txt")).to_have_attribute("data-wire-kind", "text")
    assert not errors, errors
    browser.close()
    print("OK: ja/en typed terminals and wires, arrays, order, flow, debugger, drafts and undo")
