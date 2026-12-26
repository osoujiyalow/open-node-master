"""Edit the previewed key on the second page without changing the wired selector."""
from copy import deepcopy
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def arms(doc):
    return next(n["op"]["text_branch"]["arms"] for n in doc["graph"]["nodes"] if n["id"] == "mode")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    page.select_option("#example", label="conditional_regions")
    original = page.evaluate("project")
    # Several keys share the target. Focus must follow the exact key, not the first matching body.
    table = arms(original)
    start, stop = table["測定開始"], table["停止"]
    table.clear()
    table["測定開始"] = start
    for i in range(1, 24):
        table["停止" if i == 22 else f"測定-{i:02d}"] = stop
    renamed = "測定終了"
    expected = deepcopy(original)
    arms(expected)[renamed] = arms(expected).pop("停止")

    card = page.locator('#nodes .node[data-id="mode"]')
    choice = card.locator(".branchChoice")
    preview = choice.locator("option:checked")
    edit = card.locator(".branchEditKey")
    dialog = page.locator("#branchEditor")
    keys = dialog.locator("textarea.branchKey")
    field = keys.nth(2)
    apply = dialog.locator("#branchApply")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def open_at(key):
        expect(preview).to_contain_text(key)
        edit.click()
        expect(dialog.locator("#branchPage")).to_have_text("2 / 2")
        expect(keys).to_have_count(4)
        expect(field).to_have_value(key)
        expect(field).to_be_focused()
        assert field.evaluate("b => b.selectionStart === 0 && b.selectionEnd === b.value.length")

    def run():
        assert page.evaluate("node('command').op.constant") == "測定開始"
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"status": "測定中 / Running", "result": 12}, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '表示中のキー / Previewed key')", original)
        card.locator(".branchExpand").click()
        expect(preview).to_contain_text("測定開始")
        before = snapshot()
        # Renaming an early entry to a key on a later page must not
        # move focus to the unchanged key.
        edit.click()
        expect(keys.first).to_have_value("測定開始")
        keys.first.fill("停止")
        apply.click()
        expect(keys.first).to_be_focused()
        expect(keys.first).to_have_attribute("aria-invalid", "true")
        expect(dialog.locator("#branchPage")).to_have_text("1 / 2")
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        assert snapshot() == before
        card.locator(".branchNext").click()
        choice.select_option(value="24")  # Default has no key.
        expect(edit).to_be_disabled()
        choice.select_option(value="22")
        expect(edit).to_be_enabled()
        open_at("停止")
        field.fill("取消用の下書き")
        dialog.locator("#branchCancel").click()
        dialog.wait_for(state="detached")
        assert snapshot() == before

        open_at("停止")
        field.fill("測定開始")
        apply.click()
        expect(dialog.locator("#branchError")).to_contain_text("重複" if lang == "ja" else "Duplicate")
        expect(field).to_be_focused()
        expect(field).to_have_attribute("aria-invalid", "true")
        assert snapshot() == before

        # Chromium composition events exercise the conversion guard without relying on a host IME.
        field.press("Control+a")
        reading = "そくていしゅうりょう"
        cdp.send("Input.imeSetComposition", {
            "text": reading, "selectionStart": len(reading), "selectionEnd": len(reading),
        })
        assert page.evaluate("composing") and field.input_value() == reading
        apply.evaluate("b => b.click()")
        expect(dialog).to_be_visible()
        assert snapshot() == before
        cdp.send("Input.insertText", {"text": renamed})
        expect(field).to_have_value(renamed)
        apply.click()
        dialog.wait_for(state="detached")
        expect(preview).to_contain_text(renamed)
        assert page.evaluate("project") == expected
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        run()
        expect(preview).to_contain_text(renamed)
        page.click("#undo")
        assert page.evaluate("project") == original
        assert page.evaluate("[undo.length, redo.length]") == [0, 1]
        run()

    # The last visible key is not necessarily the wired one. If a preview
    # changes during validation, never apply the draft to either occurrence.
    page.evaluate("doc => load(doc, 'Stale preview')", original)
    card.locator(".branchExpand").click()
    card.locator(".branchNext").click()
    choice.select_option(value="22")
    open_at("停止")
    field.fill("別のキー")
    before = snapshot()
    page.evaluate("""() => {
        const check = encodeProject;
        encodeProject = async draft => {
            encodeProject = check;
            const result = await check(draft);
            const choice = document.querySelector('.branchChoice');
            choice.value = '21';
            choice.dispatchEvent(new Event('change'));
            return result;
        };
    }""")
    apply.click()
    expect(dialog.locator("#branchError")).to_contain_text("changed")
    assert snapshot() == before
    dialog.locator("#branchCancel").click()
    dialog.wait_for(state="detached")
    expect(preview).to_contain_text("測定-21")

    # Numeric keys sort before other object keys. Keep the selected draft
    # through a move to page one, and use Default when the row is removed.
    choice.select_option(value="22")
    open_at("停止")
    field.fill("0")
    apply.click()
    dialog.wait_for(state="detached")
    expect(preview).to_have_text('1 · "0"')
    expect(choice).to_be_focused()
    edit.click()
    expect(keys.first).to_have_value("0")
    expect(keys.first).to_be_focused()
    dialog.locator(".branchDelete").first.click()
    apply.click()
    dialog.wait_for(state="detached")
    expect(preview).to_contain_text("Default")
    expect(edit).to_be_disabled()
    assert page.evaluate("node('command').op.constant") == "測定開始"
    run()

    assert not errors, errors
    browser.close()
    print("OK: ja/en exact branch key focus, default guard, cancel, duplicate, composition, preview and undo")
