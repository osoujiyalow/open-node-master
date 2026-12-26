"""Opening the Case editor targets the exact preview row, including after search."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
keys = [f"測定点{i}" for i in range(101)]
keys += ["", "default", "測定\r\n開始", "測定\n開始", "日本語の校正"]
arms = {key: 1000 + i for i, key in enumerate(keys)}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    card = page.locator('#nodes [data-id="sample"]')
    pick = card.locator(".caseSelect")
    edit = card.locator(".caseEdit")
    frame = page.locator("#caseFrame")
    fields = frame.locator("textarea.key")
    values = frame.locator(".val")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def preview(key):
        if not pick.is_visible():
            card.locator(".caseExpand").click()
        if key is None:
            pick.select_option(value="default")
        else:
            i = keys.index(key)
            card.locator(".caseFind").click()
            if key:
                page.fill("#caseQuery", "開始" if "開始" in key else key)
            else:
                page.click("#caseFindNext")
            page.click(f'#caseMatches button[data-index="{i}"]')
            expect(pick).to_have_value(str(i))
        assert snapshot() == before

    def open_editor(key):
        edit.click()
        expect(frame).to_be_visible()
        expect(fields).to_have_count(len(keys))
        field = frame.locator("#caseDefault") if key is None else fields.nth(keys.index(key))
        expect(field).to_be_focused()
        expect(field).to_be_in_viewport()
        if key is None:
            expect(field).to_have_value("9999")
        else:
            assert field.input_value() == key.replace("\r\n", "\n")
            expect(values.nth(keys.index(key))).to_have_value(str(arms[key]))
        assert snapshot() == before
        return field

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="bilingual")
        page.evaluate("""arms => {
            const doc = JSON.parse(JSON.stringify(project));
            doc.graph.nodes.find(n => n.id === "sample").op.case = {arms, default:9999};
            load(doc, "編集の開始位置");
        }""", arms)
        assert page.evaluate("Object.keys(node('sample').op.case.arms)") == keys
        before = snapshot()
        for key in (None, "default", "", keys[0], keys[-1], "測定\r\n開始"):
            preview(key)
            open_editor(key)
            page.click("#frameBack")
            expect(frame).not_to_be_visible()
            assert snapshot() == before

        # LF and CRLF normalize to identical textarea values. Only the LF row changes.
        key = "測定\n開始"
        preview(key)
        page.dispatch_event("#search", "compositionstart")
        edit.evaluate("b => b.click()")
        expect(frame).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")
        field = open_editor(key)
        field.evaluate("f => f.select()")
        cdp.send("Input.imeSetComposition", {
            "text": "そくてい", "selectionStart": 4, "selectionEnd": 4,
        })
        assert page.evaluate("composing")
        assert field.input_value() == "そくてい"
        page.locator("#frameApply").evaluate("b => b.click()")
        expect(frame).to_be_visible()
        assert snapshot() == before
        new_key = "測定完了"
        cdp.send("Input.insertText", {"text": new_key})
        page.wait_for_function("!composing")
        expect(field).to_have_value(new_key)
        assert snapshot() == before
        n = page.evaluate("undo.length")
        page.click("#frameApply")
        expect(frame).not_to_be_visible()
        updated = arms.copy()
        updated[new_key] = updated.pop(key)
        assert page.evaluate("node('sample').op.case") == {"arms": updated, "default": 9999}
        assert page.evaluate("undo.length") == n + 1
        page.click("#undo")
        assert page.evaluate("node('sample').op.case") == {"arms": arms, "default": 9999}
        assert page.evaluate("undo.length") == n

    assert not errors, errors
    browser.close()
    print("OK: ja/en Case edit focus by exact key, fallback, normalized line endings, IME and undo")
