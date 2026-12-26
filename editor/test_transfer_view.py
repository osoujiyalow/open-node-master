"""DBG-010: inspect and play recorded wire transfers without running a graph."""
import json
from pathlib import Path
import re
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
example = (root / "examples/transfers.json").read_bytes()
maximum = 2**64 - 1


def event(at, source, frame=0):
    return {"at_ns": at, "graph": None, "source": source, "target": "表示", "index": 0,
            "frame": frame}


def document(*events):
    return json.dumps({"run_id": "記録 02", "incomplete": False, "events": events},
                      ensure_ascii=False).encode()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.runRequests = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(msg, ...rest) {
            if (msg?.run) ++window.runRequests;
            return post.call(this, msg, ...rest);
        };
    }""")
    button = page.locator("#transfersOpen")
    dialog = page.locator("#transferDialog")
    chooser = dialog.locator("#transferFile")
    speed = dialog.locator("#transferSpeed")
    play = dialog.locator("#transferPlay")
    step = dialog.locator("#transferStep")
    reset = dialog.locator("#transferReset")
    rows = dialog.locator("#transferRows tr")
    current = dialog.locator("#transferCurrent")
    status = dialog.locator("#transferStatus")
    warning = dialog.locator("#transferWarning")
    error = dialog.locator("#transferError")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty, result, [...selected]])")

    def unchanged():
        assert snapshot() == before
        assert page.evaluate("!job && !window.runRequests")

    def upload(payload):
        chooser.set_input_files({"name": "転送 記録.json", "mimeType": "application/json",
                                 "buffer": payload})

    def set_speed(value):
        speed.fill(value)
        speed.press("Tab")

    warnings, labels = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", label="early_exit")
        page.evaluate("""() => {
            change(() => { node("seed").label = "編集中"; });
            change(() => { node("seed").label = "変更"; });
        }""")
        page.click("#undo")
        assert page.evaluate("[undo.length, redo.length]") == [1, 1]
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        button.evaluate("b => b.click()")
        expect(dialog).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")
        button.click()
        expect(dialog).to_be_visible()
        expect(speed).to_have_value("1")
        expect(play).to_be_disabled()
        labels.add(play.inner_text())
        upload(example)
        expect(rows).to_have_count(3)
        expect(warning).to_be_visible()
        warnings.add(warning.inner_text())
        expect(dialog).to_contain_text("測定 01")
        expect(rows.last).to_contain_text("集計")
        expect(rows.last).to_contain_text("previous")
        expect(rows.last).to_contain_text("next")
        assert rows.last.locator("td").all_inner_texts() == ["集計 @1", "previous", "next", "1", "2"]
        assert rows.first.locator("td").all_inner_texts()[3:] == ["1", "1"]
        assert rows.nth(1).locator("td").all_inner_texts()[3:] == ["2", "1"]
        expect(status).to_be_visible()
        initial = current.text_content()
        step.click()
        expect(current).to_contain_text("seed")
        expect(current).to_contain_text("sum")
        first = current.text_content()
        step.click()
        expect(current).not_to_have_text(first)
        expect(current).to_contain_text("入力 2" if lang == "ja" else "Input 2")
        expect(rows.nth(1)).to_have_attribute("aria-current", "true")
        step.click()
        expect(current).to_contain_text("previous")
        expect(current).to_contain_text("next")
        step.click()
        expect(step).to_be_disabled()
        expect(current).to_contain_text("2000 ns")
        reset.click()
        expect(current).to_have_text(initial)
        set_speed("2")
        expect(play).to_be_enabled()
        play.click()
        expect(current).to_contain_text("previous")
        expect(step).to_be_disabled()
        expect(current).to_contain_text("1000 ns")
        unchanged()

        # Adjacent integer timestamps and frame numbers above 2^53 must be exact.
        upload(document(event(maximum - 2, "開始", maximum - 1),
                        event(maximum, "完了", maximum)))
        expect(rows).to_have_count(2)
        expect(warning).not_to_be_visible()
        step.click()
        expect(current).to_contain_text(str(maximum - 1))
        step.click()
        expect(current).to_contain_text(str(maximum))
        expect(current).to_contain_text("1 ns")
        unchanged()

        # Leave a long gap to test Pause without depending on millisecond timing.
        upload(document(event(0, "先頭"), event(60_000_000_000, "末尾")))
        expect(rows.first).to_contain_text("先頭")
        idle = play.inner_text()
        play.click()
        expect(current).to_contain_text("先頭")
        expect(play).not_to_have_text(idle)
        play.click()
        expect(play).to_have_text(idle)
        step.click()
        expect(current).to_contain_text("末尾")
        reset.click()

        upload(document(*(event(i, f"s{i:03}") for i in range(101))))
        expect(rows).to_have_count(100)
        expect(dialog.locator("#transferPrev")).to_be_disabled()
        dialog.locator("#transferNext").click()
        expect(rows).to_have_count(1)
        expect(rows.first).to_contain_text("s100")
        expect(dialog.locator("#transferNext")).to_be_disabled()
        dialog.locator("#transferPrev").click()
        expect(rows).to_have_count(100)
        unchanged()

        upload(document())
        expect(rows).to_have_count(0)
        expect(status).to_contain_text("0 / 0")
        expect(play).to_be_disabled()
        expect(step).to_be_disabled()
        expect(error).to_have_text("")

        for invalid in [b"{", document(event(2, "x"), event(1, "x")),
                        document(event(maximum + 1, "x")), document(event(0, ""))]:
            upload(invalid)
            expect(error).to_have_text(re.compile(r"\S"))
            expect(rows).to_have_count(0)
            expect(play).to_be_disabled()
            expect(step).to_be_disabled()
            unchanged()
            upload(example)
            expect(rows).to_have_count(3)
            expect(error).to_have_text("")

        set_speed("0")
        expect(error).to_have_text(re.compile(r"\S"))
        expect(play).to_be_disabled()
        set_speed("1")
        expect(error).to_have_text("")
        expect(play).to_be_enabled()
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        unchanged()
        page.click("#redo")
        assert page.evaluate("node('seed').label") == "変更"

    assert len(labels) == len(warnings) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en transfer replay, u64, incomplete, paging, step/pause, invalid data, no runs")
