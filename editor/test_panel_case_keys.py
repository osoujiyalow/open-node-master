"""Pick exact wired Case and text-branch keys as front-panel drafts offline."""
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

crlf, lf = "測定\r\n開始", "測定\n開始"
case_keys = ["測定開始", crlf, lf, "測定\r開始", "  ", "", "か\u3099", "が", " 停止 ", "停止", "Start"]
case = {"arms": {key: i for i, key in enumerate(case_keys, 1)}, "default": -1}
yes, no = [{"id": key, "version": 1} for key in ("yes", "no")]
branch = {"arms": {"停止": yes, "追加": yes}, "default": no}
all_keys = case_keys + ["追加"]
document = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "cmd", "op": {"constant": lf}},
        {"id": "other", "op": {"constant": "off"}},
        {"id": "orphan", "op": {"constant": "停止"}},
        {"id": "choose", "op": {"case": case}, "inputs": ["cmd"]},
        {"id": "shared", "op": {"text_branch": branch}, "inputs": ["cmd"]},
        {"id": "single", "op": {"text_branch": branch}, "inputs": ["other"]},
        *[{"id": key + "Out", "op": "display", "inputs": [key]}
          for key in ("choose", "shared", "single")],
    ]},
    "subgraphs": [{**ref, "output": "value", "graph": {"nodes": [
        {"id": "value", "op": {"constant": value}}
    ]}} for ref, value in [(yes, 10), (no, 20)]],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#caseFindDialog")
    query = dialog.locator("#caseQuery")
    matches = dialog.locator("#caseMatches button[data-index]")

    def card(key):
        return page.locator(f'#dashboard [data-input="{key}"]')

    def picker(key):
        return card(key).locator("button.panelCaseKeys")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def open_keys(source="cmd"):
        picker(source).click()
        expect(query).to_be_focused()
        expect(matches).to_have_count(len(all_keys if source == "cmd" else branch["arms"]))

    def select(key, source="cmd"):
        before = snapshot()
        open_keys(source)
        keys = all_keys if source == "cmd" else list(branch["arms"])
        if key == "Start":
            query.fill("sTaRt")
            expect(matches).to_have_count(1)
        dialog.locator(f'#caseMatches button[data-index="{keys.index(key)}"]').click()
        expect(dialog).to_have_count(0)
        assert snapshot() == before
        assert card(source).locator("textarea").input_value() == key.replace("\r\n", "\n").replace("\r", "\n")

    def run(key, other="off"):
        page.click("#dashRun")
        page.wait_for_function("!job && !composing")
        assert page.evaluate("[node('cmd').op.constant, node('other').op.constant]") == [key, other]
        expected = {"chooseOut": case["arms"].get(key, -1),
                    "sharedOut": 10 if key in branch["arms"] else 20,
                    "singleOut": 10 if other in branch["arms"] else 20}
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, 'キー選択')", document)
        page.click("#split")
        run(lf)
        for source in ("cmd", "other"):
            expect(picker(source)).to_have_text("キーを選択" if lang == "ja" else "Choose key")
        expect(card("orphan").locator("textarea")).to_be_visible()
        expect(picker("orphan")).to_have_count(0)

        # Block opening and acting on stale matches during IME composition.
        before = snapshot()
        field = card("cmd").locator("textarea")
        field.dispatch_event("compositionstart")
        picker("cmd").evaluate("b => b.click()")
        expect(dialog).to_have_count(0)
        field.dispatch_event("compositionend")
        field.fill("未適用")
        open_keys()
        query.dispatch_event("compositionstart")
        query.fill("測定")
        matches.first.evaluate("b => b.click()")
        expect(matches).to_have_count(len(all_keys))
        query.dispatch_event("compositionend", {"data": "測定"})
        expect(matches).to_have_count(4)
        query.press("Escape")
        expect(dialog).to_have_count(0)
        expect(field).to_have_value("未適用")
        assert snapshot() == before

        # The textarea renders LF for all line endings. Preserve the exact
        # selected key even if it looks identical to the previous value.
        select(crlf)
        open_keys()
        query.fill("xyz")
        expect(matches).to_have_count(0)
        dialog.locator("#caseFindClose").click()
        expect(dialog).to_have_count(0)
        assert snapshot() == before
        page.click("#dashApply")
        assert page.evaluate("[node('cmd').op.constant, undo.length]") == [crlf, 1]
        page.click("#undo")
        assert page.evaluate("node('cmd').op.constant") == lf
        page.click("#redo")
        run(crlf)
        page.click("#front")
        for key in [lf, *[k for k in all_keys if k not in (lf, crlf)]]:
            select(key)
            run(key)
        select("停止", "other")
        run("追加", "停止")
        page.click("#diagram")

    assert not errors, errors
    browser.close()
    print("OK: ja/en panel Case and text branch keys, drafts, IME, exact UTF-8, undo and run")
