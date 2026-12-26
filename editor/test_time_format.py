"""TIM-006. Localized timestamp display in the offline editor."""
from datetime import datetime
import re
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960},
                            timezone_id="America/New_York")
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def formatted(utc, zone, pattern, nanos=0):
        seconds = str(int(datetime.fromisoformat(utc + "+00:00").timestamp()))
        return page.evaluate("args => formatZonedTimestamp(...args)",
                             [{"seconds": seconds, "nanos": nanos}, zone, pattern])

    pattern = "%Y-%m-%d %H:%M%z"
    assert formatted("2024-10-27T00:30", "Europe/London", pattern) == "2024-10-27 01:30+01:00"
    assert formatted("2024-10-27T01:30", "Europe/London", pattern) == "2024-10-27 01:30+00:00"
    assert formatted("2024-10-26T15:30", "Asia/Tokyo", pattern) == "2024-10-27 00:30+09:00"
    assert formatted("2024-01-01T00:00", "Asia/Kolkata", "%H:%M%z") == "05:30+05:30"
    assert formatted("2024-01-01T00:00", "UTC", "😀" * 4096) == "😀" * 4096
    full = "%Y-%m-%d %H:%M:%S.%N%z %%"
    assert formatted("1969-12-31T23:59:59", "UTC", full, 999999999) == "1969-12-31 23:59:59.999999999+00:00 %"
    assert formatted("2024-02-29T00:00", "UTC", full, 7) == "2024-02-29 00:00:00.000000007+00:00 %"

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty, result])")

    def apply(zone, fmt):
        page.fill("#timeZone", zone)
        page.fill("#timePattern", fmt)
        page.click("#timeApply")
        assert snapshot() == before
        return (page.locator("#timeOutput").evaluate("e => e.value ?? e.textContent"),
                page.locator("#timeError").text_content().strip())

    page.select_option("#example", label="timestamp")
    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.instant") == {"seconds": "0", "nanos": 500000000}
        before = snapshot()
        page.click("#formatTime")
        page.locator("#timeDialog").wait_for(state="visible")
        assert apply("Asia/Tokyo", full) == ("1970-01-01 09:00:00.500000000+09:00 %", "")
        for invalid, position in [("日%Q", 1), ("日😀%Q", 2), ("😀%Y日%Q", 4)]:
            output, error = apply("UTC", invalid)
            assert not output and "%Q" in error, (output, error)
            assert re.search(rf"(?<!\d){position}(?!\d)", error), error
        output, error = apply("UTC", "日" * 4097)
        assert not output and "4096" in error
        output, error = apply("UTC", "%Y-%")
        assert not output and error
        output, error = apply("Unknown/Place", full)
        assert not output and error
        messages.add(error)
        assert apply("UTC", "時刻😀 %H:%M:%S.%N") == ("時刻😀 00:00:00.500000000", "")
        page.keyboard.press("Escape")
        page.locator("#timeDialog").wait_for(state="hidden")
        assert snapshot() == before
    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: London DST, Tokyo midnight, signed epoch, nanoseconds, scalar offsets, ja/en and no edits")
