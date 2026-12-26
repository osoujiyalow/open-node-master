"""Front panel palette. Exercise the offline UI, synthetic composition and diagram edits."""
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

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", index=1)
    page.click("#front")
    panel = page.locator("#dashboard")
    menu = page.locator("#panelPalette")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, [...selected]])")

    def open_palette():
        # Right-click genuine whitespace near the edge and check popup clamping.
        box = panel.locator(".dash-body").bounding_box()
        x = round(box["x"] + box["width"] - 32)
        # Each right-click now leaves a real control at its former location.
        y = round(box["y"] + box["height"] - 32 - panel.locator(".dash-field").count() * 240)
        assert page.evaluate("p => document.elementFromPoint(...p).matches('.dash-body')", [x, y])
        page.mouse.click(x, y, button="right")
        expect(menu).to_be_visible()
        expect(page.locator("#menu")).to_be_hidden()
        bounds = menu.bounding_box()
        assert 0 <= bounds["x"] <= 1440 - bounds["width"], bounds
        assert 0 <= bounds["y"] <= 960 - bounds["height"], bounds

    def item(key):
        return menu.locator(f'[data-panel-key="{key}"]')

    def keyboard_palette():
        panel.focus()
        page.keyboard.press("Shift+F10")
        expect(item("number")).to_be_focused()

    before = snapshot()
    open_palette()
    expect(menu).to_have_accessible_name("制御器と表示器")
    expect(item("text")).to_have_accessible_name("文字列")
    expect(item("number")).to_be_focused()
    page.keyboard.press("ArrowUp")
    expect(item("display")).to_be_focused()
    page.keyboard.press("Escape")
    expect(menu).to_be_hidden()
    expect(panel).to_be_focused()
    keyboard_palette()
    page.click(".dash-toolbar h2")
    expect(menu).to_be_hidden()
    assert snapshot() == before

    open_palette()
    page.keyboard.press("ArrowDown")
    page.keyboard.press("ArrowRight")
    expect(item("text")).to_be_focused()
    page.keyboard.press("Enter")
    text = page.locator("#dashInput0")
    expect(text).to_be_focused()
    expect(text).to_have_value("")
    assert page.evaluate("nodes().length === 1 && nodes()[0].op.constant === ''")
    text.dispatch_event("contextmenu", {"button": 2})
    expect(menu).to_be_hidden()
    draft = "測定開始 🧪 / Start"
    text.fill(draft)
    before = snapshot()
    # The same secondary press may finish composition before contextmenu.
    blank = panel.locator(".dash-outputs")
    text.dispatch_event("compositionstart")
    blank.dispatch_event("contextmenu", {"button": 2})
    expect(menu).to_be_hidden()
    blank.dispatch_event("pointerdown", {"button": 2})
    text.dispatch_event("compositionend", {"data": draft})
    blank.dispatch_event("contextmenu", {"button": 2})
    expect(menu).to_be_hidden()
    assert snapshot() == before

    open_palette()
    item("array").click()
    expect(page.locator("#dashInput1")).to_be_focused()
    expect(text).to_have_value(draft)
    assert page.evaluate("nodes().map(n => n.op.constant)") == ["", [0]]
    assert page.evaluate("undo.length") == 2
    page.click("#dashApply")
    assert page.evaluate("nodes()[0].op.constant") == draft
    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    open_palette()
    expect(menu).to_have_accessible_name("Controls and indicators")
    expect(item("boolean")).to_have_accessible_name("Boolean")
    item("boolean").click()
    expect(panel.get_by_role("switch")).to_be_focused()
    expect(panel.get_by_role("switch")).not_to_be_checked()
    assert page.evaluate("nodes().at(-1).op.constant === false")
    for key in ("number", "enum_select", "bool_tensor", "rng_state"):
        keyboard_palette()
        item(key).click()
        assert page.evaluate("op(nodes().at(-1))") == ("constant" if key == "number" else key)
        if key == "number":
            assert page.evaluate("nodes().at(-1).op.constant === 0")
        assert page.evaluate("dashboardFields.at(-1).field === document.activeElement")

    # Tab navigation must reveal the newly inserted indicator without wiring it.
    page.click("#dashTabs")
    expect(blank).to_be_hidden()
    before_display = page.evaluate("str(project)")
    keyboard_palette()
    page.keyboard.press("End")
    expect(item("display")).to_be_focused()
    page.keyboard.press("Enter")
    expect(blank).to_be_visible()
    indicator = blank.locator("[data-output]")
    expect(indicator).to_be_focused()
    terminal = indicator.get_attribute("data-output")
    assert page.evaluate("nodes().at(-1).id") == terminal
    assert page.evaluate("op(nodes().at(-1)) === 'display' && !nodes().at(-1).inputs.length")
    indicator.dispatch_event("contextmenu", {"button": 2})
    expect(menu).to_be_hidden()
    after_display = page.evaluate("str(project)")
    page.click("#diagram")
    cards = page.locator("#nodes .node")
    expect(cards).to_have_count(8)
    expect(page.locator(f'#nodes .node[data-id="{terminal}"]')).to_have_count(1)
    assert page.evaluate("nodes().every(n => positions().has(n.id))")
    assert page.evaluate("new Set(nodes().map(n => n.id)).size") == 8
    # Use the drawn rectangles, including each node's actual size and zoom.
    bounds = cards.evaluate_all("""cards => cards.map(card => {
      const {left, top, right, bottom} = card.getBoundingClientRect();
      return {id:card.dataset.id, left, top, right, bottom};
    })""")
    for i, a in enumerate(bounds):
        assert a["right"] > a["left"] and a["bottom"] > a["top"], a
        for b in bounds[:i]:
            assert (a["right"] <= b["left"] or b["right"] <= a["left"] or
                    a["bottom"] <= b["top"] or b["bottom"] <= a["top"]), (a, b)
    page.click("#undo")
    assert page.evaluate("str(project)") == before_display
    page.click("#redo")
    assert page.evaluate("str(project)") == after_display

    # The panel shows Main while editing a definition. No insertion into either graph.
    page.evaluate("""() => {
      load({schema_version:2, graph:{nodes:[]}, subgraphs:[
        {id:'測定', version:1, output:'x', graph:{nodes:[{id:'x', op:{constant:1}}]}}
      ]}, 'scope');
      go(1);
    }""")
    page.click("#front")
    before = snapshot()
    blank.dispatch_event("contextmenu", {"button": 2})
    panel.press("Shift+F10")
    expect(menu).to_be_hidden()
    assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: front panel palette, IME, drafts, terminals, history and scope")
