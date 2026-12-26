"""UI-013. Plot timestamps and break lines at missing samples."""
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
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    assert page.evaluate("waveClock(1700000000,1e-9,3)(2)") == "1700000000.000000002"
    assert page.evaluate("waveClock(-1e308,1e308,3)(2)") == "1" + "0" * 308
    assert page.evaluate("waveClock(0,0.1,4)(3)") == "0.3"
    assert page.evaluate("""() => {
        const trace = waveTrace(Array.from({length:1000000},(_,i)=>i%2?NaN:i));
        return trace.limited && trace.segments.length <= 2050 &&
            trace.segments.every(s => s.length === 1) && trace.max === 999998;
    }""")

    def time_at(plot, key, index, expected):
        area = plot.locator(".wave-area")
        area.press(key)
        assert area.get_attribute("aria-valuenow") == str(index)
        text = plot.locator(".wave-reading").text_content()
        assert re.search(r"(?<![\d.])" + re.escape(str(expected)) + r"\s*s", text), text
        assert area.get_attribute("aria-valuetext") == text

    # Non-finite samples are deliberately created in memory, outside .onm JSON.
    page.evaluate("""() => {
        const host = document.createElement("div");
        host.id = "waveTest";
        host.style.cssText = "position:fixed;inset:0;z-index:99999;background:white";
        document.body.append(host);
        wavePlot(host, Object.freeze([1,NaN,3]), "gap", 10, 0.5).id = "gap";
        wavePlot(host, [], "empty", 10, 0.5).id = "empty";
        wavePlot(host, [Infinity,1,2,-Infinity,3,4,NaN], "gaps").id = "gaps";
    }""")
    gap = page.locator("#waveTest #gap")
    segments = gap.locator("polyline").evaluate_all("""lines => lines.map(line =>
        Array.from(line.points, p => [p.x, p.y]))""")
    assert [len(line) for line in segments] == [1, 1], segments
    first, last = segments[0][0], segments[1][0]
    assert first[0] < last[0] and first[1] > last[1]
    ticks = gap.locator(".wave-axis span").all_text_contents()
    assert "10" in ticks[0] and "11" in ticks[-1], ticks
    time_at(gap, "End", 2, 11)
    time_at(gap, "Home", 0, 10)
    time_at(gap, "ArrowRight", 1, 10.5)
    time_at(gap, "ArrowRight", 2, 11)
    empty = page.locator("#waveTest #empty")
    assert empty.locator(".wave-axis").is_visible() and not empty.locator("polyline").count()
    gaps = page.locator("#waveTest #gaps")
    assert gaps.locator("polyline").count() == 2
    assert gaps.locator("polyline").evaluate_all("""lines => lines.every(line =>
        !/NaN|Infinity/.test(line.getAttribute("points")))""")
    page.locator("#waveTest").evaluate("el => el.remove()")

    card = page.locator('.dash-card[data-output="waveform_v"]')
    start = card.locator(".waveStart")
    interval = card.locator(".waveInterval")
    apply = card.locator(".waveApply")
    error = card.locator(".waveError")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def configure(t0, dt):
        start.fill(t0)
        interval.fill(dt)
        apply.click()
        assert snapshot() == before

    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="waveform")
        page.click("#front")
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.waveform_v?.length") == 16
        before = snapshot()
        configure("10", "0.5")
        assert not error.text_content().strip()
        time_at(card, "Home", 0, 10)
        time_at(card, "ArrowRight", 1, 10.5)
        time_at(card, "End", 15, 17.5)
        ticks = card.locator(".wave-axis").text_content()
        for t0, dt in [("", "1"), ("10", "0"), ("10", "-1")]:
            configure(t0, dt)
            assert error.is_visible() and error.inner_text().strip()
            assert card.locator(".wave-axis").text_content() == ticks
            time_at(card, "End", 15, 17.5)
        messages.add(error.inner_text())
        configure("-1", "0.25")
        assert not error.text_content().strip()
        time_at(card, "Home", 0, -1)
        time_at(card, "End", 15, 2.75)
        assert snapshot() == before
        page.click("#diagram")

    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en wave times, gaps, empty axes, keyboard, invalid timing and graph isolation")
