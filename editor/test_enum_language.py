"""Enum selector/branch drafts survive a Japanese-English redraw, bound by ID."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    page.select_option("#example", label="enumeration")
    doc = page.evaluate("project")
    nodes = {n["id"]: n for n in doc["graph"]["nodes"]}
    definition = nodes["mode"]["op"]["enum_select"]["definition"]
    branch = nodes["branch"]["op"]["enum_case"]
    definition["type_id"] = branch["type_id"] = "装置\r\nmode"
    definition["items"][1].update(name="測定\r中", ja="計測\r\n中", en="Measur\ning")
    definition["items"].append({"id": 7, "name": "待機"})
    branch["arms"]["7"] = 77
    page.evaluate("doc => load(doc, '装置')", doc)
    lang = page.locator("#lang")
    label = page.locator("#panel > input").first
    after = page.locator("#panel > input").last
    apply = page.locator("#panel .primary")
    pick = page.locator("#enumSelected")
    enum_type = page.locator("#enumType")
    new_id = page.locator("#enumNewId")

    def row(i):
        return page.locator(f'#enumItems [data-item-id="{i}"]')

    def order():
        return page.locator("#enumItems [data-item-id]").evaluate_all(
            "rows => rows.map(row => Number(row.dataset.itemId))")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def switch(expected):
        lang.click()
        expect(page.locator("html")).to_have_attribute("lang", expected)
        assert snapshot() == before

    page.click('#nodes [data-id="mode"]')
    before = snapshot()
    label.fill("装置の選択")
    after.fill('["')
    new_id.fill("42")
    page.click("#enumAdd")
    row(42).locator('[data-field="name"]').fill("新しい状態")
    ja = row(42).locator('[data-field="ja"]')
    ja.focus()
    cdp.send("Input.imeSetComposition", {"text": "こうせい", "selectionStart": 4, "selectionEnd": 4})
    assert page.evaluate("composing")
    lang.click()
    expect(page.locator("html")).to_have_attribute("lang", "ja")
    page.wait_for_function("!composing")
    expect(ja).to_have_value("こうせい")
    ja.evaluate("f => f.select()")
    cdp.send("Input.imeSetComposition", {"text": "こうせい", "selectionStart": 4, "selectionEnd": 4})
    cdp.send("Input.insertText", {"text": "校正中"})
    page.wait_for_function("!composing")
    row(42).locator('[data-field="en"]').fill("Calibrating")
    row(7).locator('[data-action="delete"]').click()
    page.keyboard.press("Delete")
    row(42).locator('[data-action="up"]').click()
    page.keyboard.press("Delete")
    pick.select_option("42")
    new_id.fill("4294")
    switch("en")
    assert order() == [0, 42, 2]
    expect(pick).to_have_value("42")
    expect(pick.locator("option:checked")).to_contain_text("Calibrating")
    expect(ja).to_have_value("校正中")
    expect(row(42).locator('[data-action="up"]')).to_have_attribute("title", "Move up #42")
    expect(label).to_have_value("装置の選択")
    expect(after).to_have_value('["')
    expect(new_id).to_have_value("4294")
    expect(enum_type).to_have_value("装置mode")
    row(42).locator('[data-action="up"]').click()
    page.keyboard.press("Delete")
    after.fill("[]")
    switch("ja")
    assert order() == [42, 0, 2]
    expect(pick).to_have_value("42")
    expect(pick.locator("option:checked")).to_contain_text("校正中")
    apply.click()
    saved = page.evaluate("node('mode')")
    assert saved["label"] == "装置の選択"
    assert saved["op"]["enum_select"] == {
        "selected": 42,
        "definition": {"type_id": definition["type_id"], "items": [
            {"id": 42, "name": "新しい状態", "ja": "校正中", "en": "Calibrating"},
            *definition["items"][:2],
        ]},
    }
    page.click("#undo")
    assert page.evaluate("project") == doc

    page.click('#nodes [data-id="branch"]')
    before = snapshot()
    stop = page.locator('#enumArms [data-arm-id="0"] input')
    measure = page.locator('#enumArms [data-arm-id="2"] input')
    fallback = page.locator("#enumDefault")
    enum_type.fill("変更中")
    label.fill("状態ごとの出力")
    after.fill('["mode"')
    stop.fill("")
    measure.fill('{"dtype":')
    fallback.fill("1e")
    switch("en")
    expect(enum_type).to_have_value("変更中")
    expect(label).to_have_value("状態ごとの出力")
    expect(after).to_have_value('["mode"')
    expect(stop).to_have_value("")
    expect(measure).to_have_value('{"dtype":')
    expect(fallback).to_have_value("1e")
    expect(stop).to_have_attribute("placeholder", "Use default")
    expect(page.locator('#enumArms [data-arm-id="0"]')).to_contain_text("Stop")
    measure.fill("55")
    fallback.fill("1e2")
    after.fill('["mode"]')
    enum_type.fill("装置mode")
    switch("ja")
    expect(page.locator('#enumArms [data-arm-id="0"]')).to_contain_text("停止")
    expect(measure).to_have_value("55")
    expect(fallback).to_have_value("1e2")
    apply.click()
    saved = page.evaluate("node('branch')")
    assert saved["label"] == "状態ごとの出力" and saved["after"] == ["mode"]
    assert saved["op"]["enum_case"] == {
        "type_id": branch["type_id"], "arms": {"2": 55, "7": 77}, "default": 100,
    }
    page.click("#undo")
    assert page.evaluate("project") == doc
    assert not errors, errors
    browser.close()
    print("OK: enum bilingual drafts, IME, stable IDs, exact line endings, partial JSON and undo")
