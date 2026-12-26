"""Search all registered Case keys and enum labels without editing the project."""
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
    dialog = page.locator("#caseFindDialog")
    query = dialog.locator("#caseQuery")
    matches = dialog.locator("#caseMatches button[data-index]")
    forward = dialog.locator("#caseFindNext")
    back = dialog.locator("#caseFindPrev")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def search():
        card.locator(".caseFind").click()
        expect(dialog).to_be_visible()

    def indices(expected):
        expected = list(expected)
        expect(matches).to_have_count(len(expected))
        got = matches.evaluate_all("bs => bs.map(b => Number(b.dataset.index))")
        assert got == expected, (got, expected)

    def choose(i, value):
        dialog.locator(f'#caseMatches button[data-index="{i}"]').click()
        expect(dialog).not_to_be_visible()
        expect(card.locator(".caseSelect")).to_have_value(str(i))
        assert str(value) in card.locator(".casePreview").text_content()
        assert snapshot() == before

    captions = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="bilingual")
        keys = ["", "default", "ガ", "カ\u3099", "<img src=x>", "__proto__"]
        keys += [f"分岐{n} / ChAnNel" for n in range(201)]
        keys += ["測定開始", "あ" * 200 + "😀末尾"]
        page.evaluate("""keys => {
            const doc = JSON.parse(JSON.stringify(project));
            const arms = Object.fromEntries(keys.map((k,i) => [k, 1000+i]));
            doc.graph.nodes.find(n => n.id === "sample").op.case = {arms, default:9999};
            load(doc, "登録済みケース");
        }""", keys)
        assert page.evaluate("Object.keys(node('sample').op.case.arms)") == keys
        before = snapshot()
        card = page.locator('#nodes [data-id="sample"]')
        card.locator(".caseExpand").click()
        button = card.locator(".caseFind")
        captions.add((button.inner_text(), button.get_attribute("title"),
                      button.get_attribute("aria-label")))
        page.dispatch_event("#search", "compositionstart")
        button.evaluate("b => b.click()")
        expect(dialog).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")
        search()
        query.fill("")
        indices(range(100))
        assert not dialog.locator("#caseMatches img").count()
        forward.click()
        indices(range(100, 200))
        forward.click()
        indices(range(200, len(keys)))
        back.click()
        indices(range(100, 200))
        query.fill("aNNe")
        indices(range(6, 106))
        forward.click()
        indices(range(106, 206))
        forward.click()
        indices([206])
        choose(206, 1206)
        assert card.locator(".caseKey").text_content() == keys[206]

        search()
        query.fill("")
        indices(range(100))
        query.focus()
        cdp.send("Input.imeSetComposition", {
            "text": "そくてい", "selectionStart": 4, "selectionEnd": 4,
        })
        assert page.evaluate("composing")
        assert query.input_value() == "そくてい"
        indices(range(100))
        matches.first.evaluate("b => b.click()")
        expect(dialog).to_be_visible()
        expect(card.locator(".caseSelect")).to_have_value("206")
        cdp.send("Input.insertText", {"text": "測定"})
        page.wait_for_function("!composing")
        indices([207])
        choose(207, 1207)
        assert card.locator(".caseKey").text_content() == "測定開始"

        search()
        for term, index in [("無該当", None), ("ガ", 2), ("カ\u3099", 3),
                            ("<img", 4), ("__proto__", 5), ("😀末尾", 208),
                            ("DEFAULT", 1)]:
            query.fill(term)
            indices([] if index is None else [index])
        choose(1, 1001)
        assert card.locator(".caseKey").text_content() == "default"
        search()
        query.fill("")
        indices(range(100))
        choose(0, 1000)
        assert card.locator(".caseKey").text_content() == ""

        page.select_option("#example", label="enumeration")
        before = snapshot()
        card = page.locator('#nodes [data-id="branch"]')
        card.locator(".caseExpand").click()
        search()
        query.fill("2")
        indices([1])
        query.fill("測中" if lang == "ja" else "AsUr")
        indices([1])
        choose(1, 42)
        search()
        query.fill("停止" if lang == "ja" else "STOP")
        indices([0])
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        expect(card.locator(".caseSelect")).to_have_value("1")
        assert snapshot() == before

    dialog.wait_for(state="detached")
    page.evaluate("""() => {
        $("run").click();
        if (!job) throw Error("run did not start");
        document.querySelector(".caseFind").click();
        if ($("caseFindDialog")?.open) throw Error("opened during run");
    }""")
    page.wait_for_function("!job")
    search()
    query.fill("STOP")
    indices([0])
    page.keyboard.press("Escape")

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en Case search, paging, literal keys, IME commit, enum captions, read-only")
