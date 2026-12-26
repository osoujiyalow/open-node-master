"""Scenario 11. Exercise Chromium composition on synthetic data, not a Windows IME."""
from multiprocessing import get_context
from pathlib import Path
import shutil
import sys
from time import monotonic

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


def exercise(html, progress):
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
        page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1200})
        page.set_default_timeout(15000)
        errors, workers = [], []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.on("worker", lambda _: workers.append(True))
        page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
        cdp = page.context.new_cdp_session(page)

        def compose(text):
            cdp.send("Input.imeSetComposition", {
                "text": text, "selectionStart": len(text), "selectionEnd": len(text),
            })

        for lang in ("ja", "en"):
            if lang == "en":
                page.click("#lang")
            assert page.locator("html").get_attribute("lang") == lang
            for kind in ("text", "enum"):
                if kind == "text":
                    page.evaluate("load(examples.bilingual, '文字列')")
                    page.click('#nodes [data-id="sample"]')
                    a, b = page.query_selector_all("#panel textarea.key")[:2]
                    b.fill("停止")
                else:
                    page.evaluate("load(examples.enumeration, '列挙')")
                    page.click('#nodes [data-id="mode"]')
                    a, b = [page.query_selector(f'#enumItems [data-item-id="{i}"] [data-field="ja"]')
                            for i in (2, 0)]
                # Keep the original elements. A locator could find replacements
                # after an unexpected redraw and hide a lost focus or commit.
                b.scroll_into_view_if_needed()
                box = b.bounding_box()
                x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
                before = page.evaluate("str([project, undo, redo, dirty, scope])")
                counts = a.evaluate_handle("""a => {
                    const counts = [0,0];
                    a.addEventListener('compositionstart', () => counts[0]++);
                    a.addEventListener('compositionend', () => counts[1]++);
                    return counts;
                }""")
                starts = len(workers)
                for i in range(100):
                    # Alternate the old caption so retaining it cannot pass a commit.
                    original = ("準備", "計測中")[i % 2]
                    a.fill(original)
                    for step, action in enumerate(("cancel", "commit", "blur")):
                        a.evaluate("a => a.select()")
                        compose("そくていかいし")
                        assert a.evaluate("a => composing && a.value === 'そくていかいし'")
                        if action == "blur":
                            compose("測定開始")
                        context = f"{lang} {kind} {i+1}/100 {action}"
                        progress.send((context, monotonic()))
                        if action == "cancel":
                            compose("")
                        elif action == "commit":
                            cdp.send("Input.insertText", {"text": "測定開始"})
                        # Clicking the next field during conversion commits the
                        # current candidate. Never insert text into the new focus.
                        page.mouse.click(x, y)
                        expected = original if action == "cancel" else "測定開始"
                        ok = page.evaluate("""async ([a,b,counts,n,expected]) => {
                            await new Promise(requestAnimationFrame);
                            return a.isConnected && b.isConnected && document.activeElement === b &&
                                a.value === expected && b.value === '停止' && !composing && !job &&
                                counts[0] === n && counts[1] === n;
                        }""", [a, b, counts, 3*i + step + 1, expected])
                        progress.send((context, None))
                        assert ok, context
                        assert len(workers) == starts and not errors, (context, errors)
                    assert page.evaluate("str([project, undo, redo, dirty, scope])") == before
                counts.dispose()
        browser.close()
    progress.send(None)


def watch(channel):
    # A stalled renderer cannot run an in-page timeout. Allow setup separately
    # and include transit time, even if this process is scheduled late.
    longest = 0
    while True:
        if not channel.poll(90):
            raise TimeoutError("Browser setup or preparation did not finish")
        message = channel.recv()
        if message is None:
            return longest
        context, start = message
        remaining = 2 - (monotonic() - start)
        if remaining <= 0 or not channel.poll(remaining):
            raise TimeoutError(f"No response within 2 seconds at {context}")
        response = channel.recv()
        if response != (context, None):
            raise RuntimeError(f"Unexpected response at {context}")
        elapsed = monotonic() - start
        if elapsed > 2:
            raise TimeoutError(f"Response exceeded 2 seconds at {context}")
        longest = max(longest, elapsed)


if __name__ == "__main__":
    ctx = get_context("spawn")
    receiver, sender = ctx.Pipe(duplex=False)
    html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML
    process = ctx.Process(target=exercise, args=(html, sender))
    process.start()
    sender.close()
    try:
        maximum = watch(receiver)
        process.join(10)
        assert process.exitcode == 0, process.exitcode
    except EOFError as error:
        process.join(2)
        raise RuntimeError(f"Browser check exited early ({process.exitcode})") from error
    finally:
        receiver.close()
        if process.is_alive():
            process.kill()
        process.join()
    print(f"OK: 2 languages x 2 field types x 100 cycles x 3 actions, slowest {maximum*1000:.1f} ms")
