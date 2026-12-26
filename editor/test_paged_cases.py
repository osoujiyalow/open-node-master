"""Page through draft Case rows without normalizing keys or parsing text early."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
keys = [f"測定点{i}" for i in range(203)]
keys[0], keys[100], keys[201] = "測定\r\n開始", "測定\n開始", "測定\r開始"
arms = {k: 1000 + i for i, k in enumerate(keys)}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes [data-id="sample"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def check_page(i, count):
        expect(fields).to_have_count(count)
        expect(values).to_have_count(count)
        expect(values.first).to_have_value(str(1000 + 100 * i))
        expect(status).to_be_visible()
        assert status.inner_text().strip()
        if i == 0:
            expect(back).to_be_disabled()
        if i == 2:
            expect(forward).to_be_disabled()
        assert snapshot() == before

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        for frame in (True, False):
            page.select_option("#example", label="bilingual")
            page.evaluate("""arms => {
                const doc = JSON.parse(JSON.stringify(project));
                doc.graph.nodes.find(n => n.id === "sample").op.case = {arms, default:9999};
                load(doc, "203件");
            }""", arms)
            before = snapshot()
            root = page.locator("#caseFrame" if frame else "#panel")
            fields = root.locator("textarea.key")
            values = root.locator(".val")
            back = root.locator(".casePagePrev")
            forward = root.locator(".casePageNext")
            status = root.locator(".casePageStatus")
            apply = root.locator("#frameApply" if frame else ".primary")
            add = root.locator("#caseAdd") if frame else root.get_by_role(
                "button", name="＋ ケース" if lang == "ja" else "＋ Case", exact=True)
            if frame:
                card.locator(".caseExpand").click()
                card.locator(".caseFind").click()
                page.fill("#caseQuery", "開始")
                page.click('#caseMatches button[data-index="201"]')
                card.locator(".caseEdit").click()
                expect(fields.nth(1)).to_be_focused()
                expect(fields.nth(1)).to_have_value("測定\n開始")
                expect(values.nth(1)).to_have_value("1201")
                check_page(2, 3)
                back.click()
                check_page(1, 100)
                back.click()
            else:
                card.click()
            check_page(0, 100)
            first_status = status.inner_text()
            fields.nth(1).fill("変更した先頭ページ")
            values.nth(1).fill('{"dtype":')
            values.nth(1).dispatch_event("compositionstart")
            assert page.evaluate("composing")
            forward.evaluate("b => b.click()")
            add.evaluate("b => b.click()")
            fields.first.locator("..").locator("button").evaluate("b => b.click()")
            check_page(0, 100)
            assert status.inner_text() == first_status
            values.nth(1).dispatch_event("compositionend")
            assert not page.evaluate("composing")

            forward.click()
            page.keyboard.press("Delete")
            check_page(1, 100)
            assert status.inner_text() != first_status
            fields.nth(1).fill("二枚目のキー")
            forward.click()
            page.keyboard.press("Delete")
            check_page(2, 3)
            back.click()
            expect(fields.nth(1)).to_have_value("二枚目のキー")
            back.click()
            check_page(0, 100)
            expect(fields.nth(1)).to_have_value("変更した先頭ページ")
            expect(values.nth(1)).to_have_value('{"dtype":')
            values.nth(1).fill("5001")

            # Adding from page one should focus the appended row on page three.
            add.click()
            check_page(2, 4)
            expect(fields.last).to_be_focused()
            fields.last.fill("変更した先頭ページ")
            values.last.fill("5002")
            apply.click()
            assert snapshot() == before
            message = "重複" if lang == "ja" else "Duplicate"
            expect(page.locator("#report.error")).to_contain_text(message)
            fields.last.fill("追加した分岐")
            fields.nth(2).locator("..").locator("button").click()
            page.keyboard.press("Delete")
            check_page(2, 3)
            expect(fields.last).to_have_value("追加した分岐")
            back.click()
            n = page.evaluate("undo.length")
            apply.click()
            expected = arms.copy()
            del expected[keys[1]], expected[keys[202]]
            expected["変更した先頭ページ"] = 5001
            expected["二枚目のキー"] = expected.pop(keys[101])
            expected["追加した分岐"] = 5002
            assert page.evaluate("node('sample').op.case") == {"arms": expected, "default": 9999}
            assert page.evaluate("undo.length") == n + 1
            page.click("#undo")
            assert page.evaluate("node('sample').op.case") == {"arms": arms, "default": 9999}

    assert not errors, errors
    browser.close()
    print("OK: ja/en Case frame + inspector, 203 rows, exact keys, IME, raw drafts, add/delete, undo")
