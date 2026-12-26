"""Preview exact case keys in the parent diagram with offline Chromium and CDP."""
import shutil

from playwright.sync_api import sync_playwright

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
    card = page.locator('#nodes [data-id="sample"]')
    toggle = card.locator("button.caseExpand")
    pick = card.locator(".caseSelect")
    preview = card.locator(".casePreview")
    key_text = card.locator(".caseKey")
    edit = card.locator("button.caseEdit")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def show(key, value):
        keys = page.evaluate("Object.keys(node('sample').op.case.arms)")
        index = "default" if key is None else str(keys.index(key))
        pick.select_option(value=index)
        assert pick.input_value() == index
        assert str(value) in preview.inner_text()
        if key is not None:
            assert key_text.text_content() == key

    def cancel_preedit(field, original):
        # Chromium's composition protocol exercises selection replacement and
        # cancellation without depending on a locally installed Japanese IME.
        field.evaluate("f => { f.focus(); f.select(); }")
        cdp.send("Input.imeSetComposition", {
            "text": "そくてい", "selectionStart": 4, "selectionEnd": 4,
        })
        assert page.evaluate("composing")
        assert field.input_value() == "そくてい"
        page.locator("#frameApply").evaluate("button => button.click()")
        assert page.is_visible("#caseFrame")
        cdp.send("Input.imeSetComposition", {
            "text": "", "selectionStart": 0, "selectionEnd": 0,
        })
        page.wait_for_function("!composing")
        assert field.input_value() == original

    captions = set()
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="bilingual")
        expected = {"show_value": 42, "show_length": 4, "show_bytes": 12}
        assert run() == expected
        before = snapshot()
        original = page.evaluate("project")
        keys = page.evaluate("Object.keys(node('sample').op.case.arms)")
        toggle.click()
        assert page.locator("#nodes .inlineCase .caseSelect").is_visible()
        captions.add((edit.inner_text(), edit.get_attribute("title"), pick.inner_text()))
        show(None, 0)
        card.locator("button.casePrev").click()
        assert key_text.text_content() == keys[-1]
        card.locator("button.caseNext").click()
        assert pick.input_value() == "default"
        card.locator("button.caseNext").click()
        assert key_text.text_content() == keys[0]
        show("測定開始", 20)
        show("校正", 10)
        page.click('#nodes [data-id="command"]')
        assert page.evaluate("[...selected]") == ["command"]
        key_text.click()
        page.keyboard.press("Delete")
        assert snapshot() == before
        assert page.evaluate("[...selected]") == ["command"]
        assert run() == expected
        assert key_text.text_content() == "校正"
        page.click("#lang")
        assert key_text.text_content() == "校正"
        page.click("#lang")
        assert snapshot() == before

        # Ignore preview navigation and editor activation during composition.
        page.dispatch_event("#search", "compositionstart")
        card.locator("button.caseNext").click()
        edit.click()
        assert not page.locator("#caseFrame").count()
        assert key_text.text_content() == "校正"
        page.dispatch_event("#search", "compositionend")
        toggle.click()
        assert not pick.is_visible()
        assert snapshot() == before
        toggle.click()
        show("測定開始", 20)
        edit.click()
        page.wait_for_selector("#caseFrame")
        fields = page.locator("#caseFrame .key")
        assert fields.evaluate_all("items => items.map(x => x.value)") == keys
        cancel_preedit(fields.nth(keys.index("測定開始")), "測定開始")
        page.click("#frameBack")
        assert snapshot() == before
        assert run() == expected

        # Identical-looking strings have distinct keys. Neither an empty key
        # nor the literal word "default" is the fallback branch.
        arms = {"ガ": 11, "カ\u3099": 12, "": 13, "default": 14, "測定開始": 15}
        page.evaluate("""([doc, arms]) => {
            const item = id => doc.graph.nodes.find(n => n.id === id);
            item("sample").op.case = {arms, default:99};
            item("command").op.constant = "カ\\u3099";
            load(doc, "文字の区別");
        }""", [original, arms])
        before = snapshot()
        toggle.click()
        for key, value in arms.items():
            show(key, value)
        show(None, 99)
        assert run() == {"show_value": 26, "show_length": 2, "show_bytes": 6}
        assert pick.input_value() == "default"
        assert snapshot() == before
        toggle.click()
        assert not pick.is_visible()
        assert snapshot() == before

        # Put an emoji on each UTF-16 clipping boundary. The menu, key,
        # and quoted preview must omit the whole emoji at the cut.
        prefix = "あ" * 99
        long_key = prefix + "😀" + "い" * 1946
        arms = {f"分岐{i}": str(i) for i in range(100)}
        arms[long_key + "😀末尾"] = "う" * 2046 + "😀末尾"
        page.evaluate("""([doc, arms]) => {
            doc.graph.nodes = doc.graph.nodes.filter(n =>
                ["command", "sample", "show_value"].includes(n.id));
            const item = id => doc.graph.nodes.find(n => n.id === id);
            item("sample").op.case = {arms, default:"fallback"};
            item("show_value").inputs = ["sample"];
            load(doc, "101件");
        }""", [original, arms])
        before = snapshot()
        toggle.click()
        pick.select_option(value="0")
        assert pick.locator("option").count() == 101
        pick.press("PageDown")
        assert pick.input_value() == "100"
        assert pick.locator("option").count() == 2
        assert pick.locator("option:checked").text_content().endswith(prefix + "…")
        assert key_text.text_content() == long_key + "…"
        assert preview.text_content() == '"' + "う" * 2046 + "…"
        pick.press("PageUp")
        assert pick.input_value() == "0"
        assert key_text.text_content() == "分岐0"
        card.locator("button.casePrev").click()
        assert pick.input_value() == "default"
        card.locator("button.casePrev").click()
        assert pick.input_value() == "100"
        card.locator("button.caseNext").click()
        assert pick.input_value() == "default"
        assert "fallback" in preview.text_content()
        assert snapshot() == before
        toggle.click()

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en inline Case, navigation, fallback, distinct Unicode, IME and read-only preview")
