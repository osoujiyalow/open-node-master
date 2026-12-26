"""Japanese/English switches preserve local Case drafts without applying edits."""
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
    page.select_option("#example", label="bilingual")
    original = page.evaluate("project")
    card = page.locator('#nodes [data-id="sample"]')
    language = page.locator("#lang")
    panel_label = page.locator("#panel .caseDraftLabel")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def load(arms, label):
        page.evaluate("""([doc, arms, label]) => {
            const branch = doc.graph.nodes.find(n => n.id === "sample");
            branch.op.case = {arms, default:9000};
            branch.label = label;
            load(doc, label);
        }""", [original, arms, label])
        if frame:
            card.dblclick()
        else:
            card.click()
        expect(keys.first).to_be_visible()

    for size in (4, 203):
        arms = {f"測定点{i}": 1000+i for i in range(size)}
        arms = {("開始\r\n終了" if i == 0 else "開始\n終了" if i == 1 else k): v
                for i, (k, v) in enumerate(arms.items())}
        for frame in (True, False):
            root = page.locator("#caseFrame" if frame else "#panel")
            keys = root.locator("textarea.key")
            values = root.locator(".val")
            fallback = root.locator("#caseDefault" if frame else ".caseDraftDefault")
            apply = root.locator("#frameApply" if frame else ".primary")
            load(arms, "元の名称")
            before = snapshot()
            previous = page.evaluate("project")
            expect(page.locator("html")).to_have_attribute("lang", "ja")
            add = root.locator("#caseAdd") if frame else root.get_by_role(
                "button", name="＋ ケース", exact=True)

            # A real pointer press may commit preedit on blur before click.
            # The same press must never also switch the UI language.
            field = keys.nth(2)
            field.evaluate("f => f.select()")
            cdp.send("Input.imeSetComposition", {
                "text": "こうせい", "selectionStart": 4, "selectionEnd": 4,
            })
            assert page.evaluate("composing")
            language.click()
            page.keyboard.press("Delete")
            expect(page.locator("html")).to_have_attribute("lang", "ja")
            expect(field).to_have_value("こうせい")
            assert snapshot() == before
            page.wait_for_function("!composing")

            field.evaluate("f => f.select()")
            cdp.send("Input.imeSetComposition", {
                "text": "こうせい", "selectionStart": 4, "selectionEnd": 4,
            })
            cdp.send("Input.insertText", {"text": "校正済み🌐"})
            page.wait_for_function("!composing")
            expect(field).to_have_value("校正済み🌐")
            values.nth(2).fill('{"dtype":')
            fallback.fill("9e")
            if not frame:
                panel_label.fill("仮の名前 / Draft")
            add.click()
            keys.last.fill("追加された行")
            keys.nth(-2).locator("..").locator("button").click()
            count = 3 if size == 203 else size
            expect(keys).to_have_count(count)
            values.last.fill("8e")
            language.click()
            page.keyboard.press("Delete")
            expect(page.locator("html")).to_have_attribute("lang", "en")
            expect(keys.first).to_have_attribute("aria-label", "Key")
            expect(values.first).to_have_attribute("aria-label", "Output value")
            expect(keys).to_have_count(count)
            expect(keys.last).to_have_value("追加された行")
            expect(values.last).to_have_value("8e")
            expect(fallback).to_have_value("9e")
            if not frame:
                expect(panel_label).to_have_value("仮の名前 / Draft")
            assert snapshot() == before

            values.last.fill("8001")
            if size == 203:
                expect(root.locator(".casePageNext")).to_be_disabled()
                root.locator(".casePagePrev").click()
                root.locator(".casePagePrev").click()
            expect(field).to_have_value("校正済み🌐")
            expect(values.nth(2)).to_have_value('{"dtype":')
            language.click()
            page.keyboard.press("Delete")
            expect(page.locator("html")).to_have_attribute("lang", "ja")
            expect(field).to_have_value("校正済み🌐")
            expect(values.nth(2)).to_have_value('{"dtype":')
            expect(fallback).to_have_value("9e")
            assert snapshot() == before
            fallback.fill("9001")
            values.nth(2).fill("7001")
            n = page.evaluate("undo.length")
            apply.click()
            expected = arms.copy()
            del expected["測定点2"], expected[f"測定点{size-1}"]
            expected.update({"校正済み🌐": 7001, "追加された行": 8001})
            assert page.evaluate("node('sample').op.case") == {"arms": expected, "default": 9001}
            assert page.evaluate("node('sample').label") == ("元の名称" if frame else "仮の名前 / Draft")
            assert page.evaluate("undo.length") == n + 1
            page.click("#undo")
            assert page.evaluate("project") == previous

            # Reuse the node ID and load another document while a draft exists.
            load(arms, "文書A")
            keys.first.fill("未確定の変更")
            fallback.fill("77")
            language.click()
            page.keyboard.press("Delete")
            expect(keys.first).to_have_value("未確定の変更")
            load({"別の文書": 123}, "文書B")
            language.click()
            page.keyboard.press("Delete")
            expect(keys).to_have_count(1)
            expect(keys.first).to_have_value("別の文書")
            expect(values.first).to_have_value("123")
            expect(fallback).to_have_value("9000")
            if not frame:
                expect(panel_label).to_have_value("文書B")

    assert not errors, errors
    browser.close()
    print("OK: ja/en Case drafts, IME click, pagination, partial JSON, apply/undo, document isolation")
