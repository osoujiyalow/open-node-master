"""UI-021. Anchor individual detached cards to their slots without changing the graph."""
import shutil

from playwright.sync_api import sync_playwright, expect

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
fixture = {
    "schema_version": 2, "subgraphs": [], "layout": {},
    "graph": {"nodes": [
        {"id": "a", "op": {"constant": 4}},
        {"id": "b", "op": {"constant": 9}},
        {"id": "p1", "label": "基準 / Reference", "op": "display", "inputs": ["a"]},
        {"id": "p2", "label": "測定 / Reading", "op": "display", "inputs": ["b"]},
    ]},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def rectangle(width, height):
        return page.evaluate("""([width,height]) => anchoredRect(
            {width,height}, {left:10,right:10,top:5,bottom:15}, {width:80,height:40}
        )""", [width, height])

    assert rectangle(200, 100) == {"x": 10, "y": 5, "width": 180, "height": 80,
                                   "scrollX": False, "scrollY": False}
    assert rectangle(70, 100) == {"x": 10, "y": 5, "width": 80, "height": 80,
                                  "scrollX": True, "scrollY": False}
    assert rectangle(100, 60) == {"x": 10, "y": 5, "width": 80, "height": 40,
                                  "scrollX": False, "scrollY": False}
    assert rectangle(1, 1) == {"x": 10, "y": 5, "width": 80, "height": 40,
                                "scrollX": True, "scrollY": True}

    assert page.evaluate("""() => {
        const slot = document.createElement("div"), card = document.createElement("article");
        slot.style.cssText = "position:fixed;width:200px;height:100px";
        slot.append(card);
        document.body.append(slot);
        anchorCard(card, {left:10,right:10,top:5,bottom:15}, {width:80,height:40});
        const normal = card.offsetWidth === 180 && card.offsetHeight === 80;
        slot.style.width = "70px";
        slot.style.height = "10px";
        const small = card.offsetWidth === 80 && card.offsetHeight === 40 &&
            slot.scrollWidth > slot.clientWidth && slot.scrollHeight > slot.clientHeight;
        slot.remove();
        return normal && small;
    }""")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def geometry(row):
        return row.evaluate("""el => {
            const slot = el.closest(".mirrorSlot"), box = el.getBoundingClientRect();
            return {width:box.width, available:slot.clientWidth, overflow:slot.scrollWidth > slot.clientWidth};
        }""")

    labels, messages = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        page.evaluate("doc => load(doc, '追従 / Anchoring')", fixture)
        page.click("#front")
        page.click("#dashRun")
        page.wait_for_function("!job")
        before = snapshot()
        with page.expect_popup() as opened:
            page.click("#dashMirror")
        panel = opened.value
        panel.on("pageerror", lambda e: errors.append(str(e)))
        panel.set_viewport_size({"width": 720, "height": 800})
        expect(panel.locator("html")).to_have_attribute("lang", lang)
        first = panel.locator('.mirrorRow[data-terminal="p1"]')
        second = panel.locator('.mirrorRow[data-terminal="p2"]')
        expect(second.locator("output")).to_have_text("9")
        summary = panel.locator("#mirrorSettings summary")
        labels.add(summary.inner_text())
        if not panel.locator("#mirrorTarget").is_visible():
            summary.click()
        panel.select_option("#mirrorTarget", value="p2")
        panel.fill("#mirrorLeft", "17")
        panel.select_option("#mirrorTarget", value="p1")
        panel.select_option("#mirrorTarget", value="p2")
        assert panel.input_value("#mirrorLeft") == "17"
        page.click("#lang")
        assert panel.input_value("#mirrorLeft") == "17"
        page.click("#lang")
        assert panel.input_value("#mirrorLeft") == "17"
        prior = geometry(first)
        settings = {"Left": 10, "Right": 10, "Top": 5, "Bottom": 15,
                    "MinWidth": 900, "MinHeight": 80}
        for key, value in settings.items():
            panel.fill("#mirror" + key, str(value))
        panel.click("#mirrorApply")
        error = panel.locator("#mirrorError")
        assert not error.text_content().strip()
        panel.wait_for_function("""() => document.querySelector(
            '.mirrorRow[data-terminal="p2"]').offsetWidth === 900""")
        assert geometry(first) == prior and not prior["overflow"]
        assert geometry(second)["overflow"]
        assert second.evaluate("""el => {
            const slot = el.closest(".mirrorSlot");
            slot.scrollLeft = 30;
            const moved = slot.scrollLeft > 0;
            slot.scrollLeft = 0;
            return moved;
        }""")

        # A rejected change must not install the other valid fields either.
        panel.fill("#mirrorMinWidth", "1000")
        panel.fill("#mirrorLeft", "-1")
        panel.click("#mirrorApply")
        assert error.is_visible() and error.inner_text().strip()
        messages.add(error.inner_text())
        assert geometry(second)["width"] == 900

        panel.set_viewport_size({"width": 2400, "height": 860})
        panel.wait_for_function("""() => document.querySelector(
            '.mirrorRow[data-terminal="p2"]').offsetWidth > 900""")
        wide = geometry(second)
        assert not wide["overflow"] and abs(wide["width"] - (wide["available"] - 20)) <= 1, wide
        panel.set_viewport_size({"width": 720, "height": 800})
        panel.wait_for_function("""() => document.querySelector(
            '.mirrorRow[data-terminal="p2"]').offsetWidth === 900""")
        assert geometry(second)["overflow"] and geometry(first) == prior
        expect(second.locator("output")).to_have_text("9")
        assert snapshot() == before
        panel.close()
        page.click("#diagram")

    assert len(labels) == len(messages) == 2, (labels, messages)
    assert not errors, errors
    browser.close()
    print("OK: ja/en anchor bounds, independent card overflow, resize, invalid settings and no edits")
