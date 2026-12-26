"""Offline Chromium regressions for EVT-006/007. Does not operate a Windows IME."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


bundle = (Path(sys.argv[1]) if len(sys.argv) > 1 else
          DEFAULT_HTML)
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1440, "height": 900}, offline=True)
    page.set_default_timeout(2000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(bundle.read_text(encoding="utf-8"), timeout=30000)
    cdp = page.context.new_cdp_session(page)
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        page.click('[data-id="sample"]')
        # Chromium's input pipeline inserts the committed text and rolls back
        # the preedit on cancellation. No direct assignment of the new key.
        keys = page.locator(".key")
        keys.nth(0).fill("")
        keys.nth(1).fill("停止")
        keys.nth(0).focus()
        cdp.send("Input.imeSetComposition", {"text": "そくていかいし", "selectionStart": 7, "selectionEnd": 7})
        assert page.evaluate("composing")
        cdp.send("Input.insertText", {"text": "測定開始"})
        assert keys.nth(0).input_value() == "測定開始"
        assert not page.evaluate("composing")
        cdp.send("Input.imeSetComposition", {"text": "追記", "selectionStart": 2, "selectionEnd": 2})
        cdp.send("Input.imeSetComposition", {"text": "", "selectionStart": 0, "selectionEnd": 0})
        assert keys.nth(0).input_value() == "測定開始"
        assert keys.nth(1).input_value() == "停止"
        # Synthesize platform-specific ordering that CDP cannot request.
        assert page.evaluate("""async () => {
            const [a,b] = document.querySelectorAll('.key');
            const ime = (field, phase) =>
                field.dispatchEvent(new CompositionEvent('composition'+phase, {bubbles:true}));
            const pin = () => document.querySelector('[data-id=command] .out');
            for (let i=0; i<100; i++) {
                const start = performance.now();
                a.focus(); ime(a,'start');
                b.focus(); ime(b,'start');
                ime(a,'end');
                if (!composing) return false;
                pin().dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));
                document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'Delete',bubbles:true}));
                $('run').click();
                if (job || wire || !selected.has('sample') || !node('sample')) return false;
                ime(b,'end');
                await new Promise(requestAnimationFrame);
                if (composing || b.value!=='停止' || a.value!=='測定開始' ||
                    performance.now()-start>2000) return false;
            }
            ime(a,'start');
            a.parentElement.remove();
            await Promise.resolve();
            return !composing && b.isConnected;
        }""")
        # A contenteditable child or an already-consumed shortcut must never
        # delete the selection behind the editor.
        assert page.evaluate("""() => {
            const box = document.createElement('div');
            box.contentEditable = true;
            document.body.append(box);
            box.dispatchEvent(new KeyboardEvent('keydown',{key:'Delete',bubbles:true}));
            box.remove();
            const key = new KeyboardEvent('keydown',{key:'Delete',bubbles:true,cancelable:true});
            key.preventDefault();
            document.body.dispatchEvent(key);
            return !!node('sample') && selected.has('sample');
        }""")
        page.click("#in")
        page.click('[data-id=command] .out')
        assert page.evaluate("wire === 'command'")
        page.keyboard.press("Escape")
        page.click("#fit")
        before = page.evaluate("str(project.layout)")
        card = page.locator('[data-id=sample]').bounding_box()
        page.mouse.move(card["x"] + 35, card["y"] + 20)
        page.mouse.down()
        page.mouse.move(2, 2, steps=4)
        assert page.evaluate("!!drag?.next")
        page.mouse.up()
        assert page.evaluate("str(project.layout)") == before
        page.click('[data-id=command]')
    assert not errors, errors
    browser.close()
print("OK: Chromium commit/cancel, stale composition ends, detached fields, shortcuts and canvas drops")
