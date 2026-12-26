"""Check the standalone manual IME page with synthetic Chromium compositions only.

This verifies the checker UI. It does not establish Windows IME acceptance.
"""
from pathlib import Path
import re
import shutil
import sys

from playwright.sync_api import expect, sync_playwright


def check_html():
    if len(sys.argv) > 1:
        return Path(sys.argv[1]).read_text(encoding="utf-8")
    if __package__:
        from .ime_check import build_check
    else:
        from ime_check import build_check
    return build_check()


def exercise(html):
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
        page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1200})
        page.set_default_timeout(15000)
        errors, workers = [], []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.on("worker", lambda _: workers.append(True))
        page.evaluate("""() => {
            window.storageCalls = 0;
            for (const name of ['localStorage','sessionStorage']) {
                Object.defineProperty(window, name, {get() {
                    window.storageCalls++;
                    throw Error('Storage is disabled in this exercise');
                }});
            }
        }""")
        page.set_content(html, timeout=60000)
        cdp = page.context.new_cdp_session(page)
        outcome = page.locator("#imeOutcome")
        count = page.locator("#imeCount")
        source = page.locator('[data-ime-field="A"]')
        target = page.locator('[data-ime-field="B"]')

        def state(expected):
            expect(outcome).to_have_attribute("data-state", expected)

        def choose(selector, value):
            control = page.locator(selector)
            if control.input_value() != value:
                control.select_option(value=value)
            state("ready")

        def check_count(expected):
            expect(count).to_have_text(re.compile(r"^\D*" + str(expected) + r"(?!\d)"))

        def compose(text):
            cdp.send("Input.imeSetComposition", {
                "text": text, "selectionStart": len(text), "selectionEnd": len(text),
            })

        def snapshot():
            return page.evaluate("str([project, undo, redo, dirty, scope])")

        def trial(action, wrong=False):
            choose("#imeAction", action)
            page.click("#imeStart")
            state("waiting")
            expect(source).to_be_focused()
            assert source.bounding_box()["y"] < target.bounding_box()["y"]
            assert page.locator("#panel :is(input,textarea,select):enabled").count() == 2
            expect(source).to_have_value("準備")
            expect(target).to_have_value("停止")
            # Keep the actual elements. A rerender could hide a lost selection.
            a, b = source.element_handle(), target.element_handle()
            assert a.evaluate("f => f.selectionStart === 0 && f.selectionEnd === f.value.length")
            before = snapshot()
            b.scroll_into_view_if_needed()
            box = b.bounding_box()
            compose("そくていかいし")
            assert a.evaluate("f => composing && f.value === 'そくていかいし'")
            text = "誤入力-test-947" if wrong else "測定開始"
            if action == "cancel":
                compose("")
            elif action == "blur":
                compose(text)
            else:
                # CDP simulates the committed value for both candidate actions.
                # It cannot operate the Windows candidate window itself.
                cdp.send("Input.insertText", {"text": text})
            state("waiting")
            page.mouse.click(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
            state("fail" if wrong else "pass")
            events = page.locator("#imeEvents").text_content()
            assert "→" in events and text not in events
            if wrong:
                assert text not in outcome.text_content()
            expected = "準備" if action == "cancel" else text
            assert page.evaluate("""([a,b,expected]) =>
                a.isConnected && b.isConnected && document.activeElement === b &&
                a.value === expected && b.value === '停止' && !composing && !job
            """, [a, b, expected])
            assert snapshot() == before
            assert not workers and not errors, errors

        state("ready")
        for selector in ("#projectTree", "#canvas", "#run", "#open", "#save"):
            expect(page.locator(selector)).to_be_hidden()
        for language in ("ja", "en"):
            choose("#imeLanguage", language)
            for kind in ("text", "enum"):
                choose("#imeKind", kind)
                check_count(0)
                for n, action in enumerate(("mouse", "enter", "cancel", "blur"), 1):
                    trial(action)
                    check_count(n)
                trial("mouse", wrong=True)
                check_count(4)

        # Switching back restores this language and field type's count.
        choose("#imeLanguage", "ja")
        choose("#imeKind", "text")
        check_count(4)
        # A focused guide button must not trigger graph shortcuts.
        page.click("#imeStart")
        before = snapshot()
        start = page.locator("#imeStart")
        for key in ("F5", "Delete", "F9"):
            start.press(key)
        assert not workers and snapshot() == before
        assert page.evaluate("!dbg.worker && !dbg.breaks.size")
        # An ordinary edit after an incorrect composition must not pass.
        source.evaluate("a => a.select()")
        compose("そくていかいし")
        cdp.send("Input.insertText", {"text": "誤確定"})
        source.fill("測定開始")
        target.click()
        state("fail")
        check_count(4)
        assert "誤確定" not in outcome.text_content()
        # A late end for A must be observed even after clicking B.
        choose("#imeAction", "blur")
        page.click("#imeStart")
        source.evaluate("""a => {
            a.dispatchEvent(new CompositionEvent('compositionstart', {bubbles:true}));
            a.value = '測定開始';
        }""")
        target.click()
        page.wait_for_timeout(80)
        state("waiting")
        send_end = """a => a.dispatchEvent(new CompositionEvent('compositionend',
            {bubbles:true, data:'測定開始'}))"""
        source.evaluate(send_end)
        state("pass")
        check_count(5)
        source.evaluate(send_end)
        state("fail")
        check_count(4)
        # A trial with no end notification must fail, even with the right value.
        page.click("#imeStart")
        source.evaluate("""a => {
            a.dispatchEvent(new CompositionEvent('compositionstart', {bubbles:true}));
            a.value = '測定開始';
        }""")
        target.click()
        state("fail")
        check_count(4)
        source.evaluate(send_end)
        state("fail")
        assert page.evaluate("window.storageCalls") == 0
        assert not workers and not errors, errors
        browser.close()


if __name__ == "__main__":
    exercise(check_html())
    print("OK: standalone IME checker UI, ja/en text and enum, synthetic Chromium input only")
