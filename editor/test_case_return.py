"""Restore an expanded text Case, its exact selected row and its viewport offline."""
import json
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

# Textareas display these keys identically. The preview and stored keys must not.
crlf = "測定開始\r\n" + "計測条件\r\n" * 18 + "停止"
lf = crlf.replace("\r\n", "\n")
long_value = "記録内容と取得時刻🧪" * 56


def fixture(size, index):
    keys = [f"項目{i}" for i in range(size)]
    keys[index - 1:index + 1] = [lf, crlf]
    arms = {key: long_value if key == crlf else "値" + str(i) for i, key in enumerate(keys)}
    return {"schema_version": 2, "layout": {}, "subgraphs": [], "graph": {"nodes": [
        {"id": "input", "op": {"constant": crlf}},
        {"id": "selector", "inputs": ["input"], "op": {"case": {"arms": arms, "default": "既定値"}}},
        {"id": "output", "op": "display", "inputs": ["selector"]},
    ]}}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    card = page.locator('#nodes .node[data-id="selector"]')
    picker = card.locator(".caseSelect")
    key = card.locator(".caseKey")
    preview = card.locator(".casePreview")
    frame = page.locator("#caseFrame")
    keys = frame.locator("textarea.key")
    apply = frame.locator("#frameApply")
    back = page.locator("#frameBack")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def case():
        return page.evaluate("node('selector').op.case")

    def viewport():
        return card.evaluate("""c => {
            const r = c.getBoundingClientRect();
            return [scale, dx, dy, r.x, r.y, r.width, r.height];
        }""")

    def scroll():
        return [field.evaluate("el => el.scrollTop") for field in (key, preview)]

    def edit(index):
        card.locator(".caseEdit").click()
        expect(frame).to_be_visible()
        target = keys.nth(index % 100 if size > 200 else index)
        expect(target).to_be_focused()
        return target

    def returned(expected_key, value):
        expect(frame).to_have_count(0)
        expect(card.locator(".caseExpand")).to_have_attribute("aria-expanded", "true")
        expect(picker).to_be_visible()
        assert page.evaluate("[scope, frameTrail().length, [...selected]]") == [0, 0, ["selector"]]
        assert viewport() == view, (view, viewport())
        if expected_key is None:
            expect(picker).to_have_value("default")
        else:
            expect(picker).to_have_value(str(list(case()["arms"]).index(expected_key)))
            assert key.text_content() == expected_key
        assert json.loads(preview.text_content()) == value

    def compose(target, reading, text):
        target.focus()
        target.press("Control+a")
        cdp.send("Input.imeSetComposition", {
            "text": reading, "selectionStart": len(reading), "selectionEnd": len(reading),
        })
        assert page.evaluate("composing")
        before = snapshot()
        for button in (apply, back):
            button.evaluate("b => b.click()")
            expect(frame).to_be_visible()
        assert snapshot() == before
        cdp.send("Input.insertText", {"text": text})
        expect(target).to_have_value(text)

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for size, index in ((200, 199), (203, 201)):
            page.evaluate("doc => load(doc, '選択位置 / Selection')", fixture(size, index))
            original = case()
            before = snapshot()
            card.locator(".caseExpand").click()
            page.click("#out")
            area = page.locator("#canvas").bounding_box()
            page.mouse.move(area["x"] + 8, area["y"] + 8)
            page.mouse.down()
            page.mouse.move(area["x"] + 39, area["y"] + 25, steps=3)
            page.mouse.up()
            for _ in range(index // 100):
                picker.press("PageDown")
            picker.select_option(str(index))
            assert key.text_content() == crlf
            key.evaluate("e => e.scrollTop = 42")
            preview.evaluate("e => e.scrollTop = 59")
            view, offsets = viewport(), scroll()
            assert min(offsets) > 0, offsets

            # Back discards a converted draft and restores both scrollable cells.
            target = edit(index)
            expect(target).to_have_value(lf)
            compose(target, "かりのなまえ", "仮の名前")
            back.click()
            returned(crlf, long_value)
            assert scroll() == offsets, (scroll(), offsets)
            assert snapshot() == before

            # A duplicate must leave the complete form and its draft visible.
            target = edit(index)
            target.fill("項目0")
            apply.click()
            expect(frame).to_be_visible()
            expect(target).to_have_value("項目0")
            expect(page.locator("#report")).to_contain_text("重複" if lang == "ja" else "Duplicate")
            assert snapshot() == before
            back.click()
            returned(crlf, long_value)
            assert scroll() == offsets

            # Editing only the output must keep CRLF distinct from the adjacent LF row.
            target = edit(index)
            target.locator("..").locator(".val").fill(json.dumps(long_value + "完", ensure_ascii=False))
            apply.click()
            returned(crlf, long_value + "完")
            assert scroll() == offsets
            assert case()["arms"][lf] == original["arms"][lf]
            assert page.evaluate("undo.length") == 1

            # Remove an earlier row after renaming: a stored row index is now stale.
            target = edit(index)
            compose(target, "そくていかいし", "測定開始")
            keys.nth(0).locator("..").locator("button").click()
            apply.click()
            returned("測定開始", long_value + "完")
            assert crlf not in case()["arms"]
            assert page.evaluate("undo.length") == 2

            target = edit(index - 1)
            expect(target).to_have_value("測定開始")
            target.locator("..").locator("button").click()
            apply.click()
            returned(None, "既定値")
            assert "測定開始" not in case()["arms"]
            assert page.evaluate("undo.length") == 3
            card.locator(".caseEdit").click()
            expect(frame.locator("#caseDefault")).to_be_focused()
            back.click()
            returned(None, "既定値")

    assert not errors, errors
    browser.close()
    print("OK: ja/en expanded Case return, 200/203 rows, CRLF, scrolling, IME, duplicate, rename and delete")
