"""Collect an internal For value on every completed iteration, including the last."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def nodes(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#collectionDialog")
    every = dialog.locator("#collectionAll")
    value = dialog.locator("#collectionValue")
    accept = dialog.locator("#collectionAccept")
    apply = dialog.locator("#collectionApply")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def open_dialog():
        page.click('#nodes [data-id="loop"] .nodeTitle', button="right")
        page.click('#menu [data-action="collect-values"]')
        expect(dialog).to_be_visible()

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def configure():
        open_dialog()
        value.select_option("state")
        # A previous conditional choice must not silently filter the output.
        accept.select_option("keep")
        every.check()
        expect(accept).to_be_disabled()
        every.uncheck()
        expect(accept).to_be_enabled()
        every.check()
        expect(accept).to_be_disabled()

    def submit():
        apply.click()
        expect(dialog).not_to_be_visible()

    captions = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="collect")
        original = page.evaluate("project")
        expected = {"accepted": [4, 5], "positions": [1, 2], "history": [3, 4, 5]}
        before = snapshot()
        configure()
        captions.add(every.evaluate("e => Array.from(e.labels, l => l.textContent).join(' ')"))
        value.dispatch_event("compositionstart")
        apply.click()
        expect(dialog).to_be_visible()
        value.dispatch_event("compositionend")
        assert snapshot() == before
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        assert snapshot() == before

        configure()
        submit()
        added = page.evaluate("project")
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        display, = page.evaluate("[...selected]")
        main = nodes(added)
        assert display not in nodes(original) and main[display]["op"] == "display"
        assert added["subgraphs"][0]["stop"] == "done"
        assert added["subgraphs"][0]["exports"][:2] == ["i", "keep"]
        config = main[main[display]["inputs"][0]]["op"]["collect"]
        assert config["value"] == "state" and config["accept"] != "keep"
        assert nodes(added["subgraphs"][0])[config["accept"]]["op"] == {"constant": True}
        assert {"state", config["accept"]} <= set(added["subgraphs"][0]["exports"])
        # Each previous state precedes its corresponding updated value.
        run({**expected, display: [2, 3, 4]})
        once = snapshot()
        configure()
        submit()
        assert snapshot() == once
        assert page.evaluate("[...selected]") == [display]
        page.click("#undo")
        assert page.evaluate("project") == original
        run(expected)
        page.click("#redo")
        assert page.evaluate("project") == added

        for limit, early, states in [(0, True, []), (2, True, [2, 3]), (5, False, [2, 3, 4, 5, 6])]:
            doc = deepcopy(added)
            nodes(doc)["count"]["op"]["constant"] = limit
            nodes(doc)["loop"]["op"]["for_loop"]["early_exit"] = early
            page.evaluate("doc => load(doc, '反復数')", doc)
            history = [s + 1 for s in states]
            run({"accepted": [x for x in history if x > 3],
                 "positions": [i for i, x in enumerate(history) if x > 3],
                 "history": history, display: states})

        # No Boolean node exists in this body. Collection still needs to work.
        page.select_option("#example", label="early_exit")
        plain = page.evaluate("project")
        del nodes(plain)["loop"]["op"]["for_loop"]["early_exit"]
        body = plain["subgraphs"][0]
        del body["stop"]
        body["graph"]["nodes"] = [n for n in body["graph"]["nodes"] if n["id"] != "done"]
        page.evaluate("doc => load(doc, '条件なし')", plain)
        open_dialog()
        value.select_option("i")
        every.check()
        expect(accept).to_be_disabled()
        submit()
        indices, = page.evaluate("[...selected]")
        run({"completed": 5, "history": [3, 4, 5, 6, 7], "final": 7, indices: [0, 1, 2, 3, 4]})

        # A stop flag that happens to be true is not an always-accept gate.
        controlled = deepcopy(original)
        body = controlled["subgraphs"][0]
        body["exports"].append("done")
        nodes(body)["done"].update(op={"constant": True}, inputs=[])
        page.evaluate("doc => load(doc, '停止条件')", controlled)
        configure()
        submit()
        controlled = page.evaluate("project")
        display, = page.evaluate("[...selected]")
        nodes(controlled["subgraphs"][0])["done"]["op"]["constant"] = False
        page.evaluate("doc => load(doc, '停止条件を変更')", controlled)
        run({"accepted": [4,5,6,7], "positions": [1,2,3,4],
             "history": [3,4,5,6,7], display: [2,3,4,5,6]})

        shared = deepcopy(original)
        shared["graph"]["nodes"].append({**nodes(shared)["loop"], "id": "other"})
        page.evaluate("doc => load(doc, '共有の本体')", shared)
        before = snapshot()
        open_dialog()
        if every.count():
            assert not every.is_visible() or every.is_disabled()
            # Even a stale or forced checkbox cannot authorize a shared edit.
            every.evaluate("e => { e.checked = true; e.dispatchEvent(new Event('change')); }")
            apply.click()
            assert snapshot() == before
        if dialog.is_visible():
            page.click("#collectionCancel")
            expect(dialog).not_to_be_visible()
        assert snapshot() == before

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en collect all, no predicate, early exit, zero trips, reuse, undo and shared body")
