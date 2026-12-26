"""Check the offline canvas palette, keyboard navigation and undo at non-unit zoom."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", index=1)
    menu = page.locator("#menu")
    palette = menu.locator("#diagramPalette")
    search = palette.locator("#diagramSearch")
    results = palette.locator("#diagramResults")
    keys = results.locator("[data-palette-key]")
    canvas = page.locator("#canvas")
    empty = page.evaluate("project")
    catalog = page.evaluate("[...items.keys()].sort()")

    def open_palette():
        page.mouse.click(x, y, button="right")
        expect(palette).to_be_visible()
        expect(search).to_be_focused()
        expect(search).to_have_value("")
        assert sorted(keys.evaluate_all("buttons => buttons.map(b => b.dataset.paletteKey)")) == catalog

    for lang, kind, query, label in (
        ("ja", "for_loop", "回数指定", "For"),
        ("en", "while_loop", "ＷＨＩＬＥ", "While"),
    ):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        box = canvas.bounding_box()
        x = round(box["x"] + box["width"] * 0.76)
        y = round(box["y"] + box["height"] * 0.68)
        page.mouse.move(x, y)
        page.mouse.wheel(0, -120)
        page.wait_for_function("scale > 1")
        before = page.evaluate("str([project, undo, redo, dirty, scope, [...selected]])")

        open_palette()
        expect(results.locator('[data-palette-key="constant"]')).to_have_accessible_name(
            "定数" if lang == "ja" else "Constant")
        search.fill("no-such-onm-function")
        expect(keys).to_have_count(0)
        expect(results.get_by_role("status")).to_be_visible()
        search.press("Enter")
        expect(search).to_be_focused()
        search.fill("ctl-001")
        expect(keys).to_have_count(1)
        expect(keys.first).to_have_attribute("data-palette-key", "for_loop")
        search.press("Escape")
        expect(menu).to_be_hidden()
        assert page.evaluate("str([project, undo, redo, dirty, scope, [...selected]])") == before

        open_palette()
        search.dispatch_event("compositionstart")
        search.fill(query)
        search.press("Enter")
        expect(palette).to_be_visible()
        assert page.evaluate("str([project, undo, redo, dirty, scope, [...selected]])") == before
        search.dispatch_event("compositionend", {"data": query})
        hit = results.locator(f'[data-palette-key="{kind}"]')
        expect(hit).to_have_accessible_name(label)
        expect(keys.first).to_have_attribute("data-palette-key", kind)
        if lang == "ja":
            search.press("ArrowDown")
            expect(hit).to_be_focused()
        page.keyboard.press("Enter")
        expect(menu).to_be_hidden()
        card = page.locator("#nodes .node")
        expect(card).to_have_count(1)
        assert page.evaluate("op(nodes()[0])") == kind
        assert page.evaluate("defs().length === 1 && frameTarget(nodes()[0], 0) === defs()[0]")
        # The menu is clamped near the viewport edge. Placement uses the original click.
        pos = card.bounding_box()
        assert abs(pos["x"] + pos["width"] / 2 - x) < 2, pos
        assert abs(pos["y"] + pos["height"] / 2 - y) < 2, pos

        card.click(button="right")
        expect(palette).to_have_count(0)
        expect(menu.locator('[data-action="open"]')).to_be_visible()
        expect(menu.locator('[data-action="delete"]')).to_be_visible()
        page.keyboard.press("Escape")
        expect(menu).to_be_hidden()
        card.click()
        selected_before = page.evaluate("str([project, [...selected], undo])")
        assert page.evaluate("selected.size") == 1
        page.mouse.click(round(box["x"] + 35), round(box["y"] + 35), button="right")
        search.press("ArrowDown")
        expect(keys.first).to_be_focused()
        page.keyboard.press("Delete")
        expect(search).to_be_focused()
        search.press("Escape")
        assert page.evaluate("str([project, [...selected], undo])") == selected_before
        page.click("#undo")
        expect(card).to_have_count(0)
        assert page.evaluate("project") == empty
        expect(page.locator("#undo")).to_be_disabled()

    assert not errors, errors
    browser.close()
    print("OK: ja/en canvas palette, IME, cancel, exact placement, node menu and undo")
