"""Offline periodic timing, monitor settings, validation and project round trip."""
import json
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
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("!!result?.outputs"), page.inner_text("#report")
        return page.evaluate("result.outputs")

    page.select_option("#example", label="timing")
    assert "時間制御" in page.inner_text("#palette")
    outputs = run()
    assert outputs["starts"] == [3000, 10000, 20000, 40000, 50000]
    assert outputs["intervals"] == [7000, 10000, 20000, 10000]
    assert outputs["jitter"] == [-3000, 0, 10000, 0]
    assert outputs["max_jitter"] == [10000]
    assert outputs["overrun"] == [0, 0, 5000, 0, 0]
    assert outputs["skipped"] == [0, 0, 1, 0, 0]
    for node in ("pace", "tap_intervals"):
        assert page.evaluate("id => typeOf(current(), id)", node) == "array"

    before = page.evaluate("project")
    page.evaluate("id => connect(node(id), 0, '')", "tap_intervals")
    assert page.evaluate("id => node(id).inputs", "tap_intervals") == []
    page.click("#undo")
    assert page.evaluate("project") == before
    page.evaluate("connect(node('tap_intervals'), 0, 'work')")
    assert "直接" in page.inner_text("#report.error")
    assert page.evaluate("node('tap_intervals').inputs") == ["pace"]
    page.click('[data-id="tap_intervals"]')
    page.select_option("#timingField", value="skipped")
    page.click("#panel .primary")
    assert run()["intervals"] == outputs["skipped"]
    page.select_option("#timingField", value="intervals")
    page.click("#panel .primary")

    page.click('[data-id="pace"]', button="right")
    page.click('#menu [data-action="extract"]')
    assert "一緒" in page.inner_text("#report.error")
    assert page.evaluate("defs().length") == 0

    page.click('[data-id="pace"]')
    assert page.locator("#waitMode option:checked").text_content() == "周期境界待機"
    page.fill("#timing_period_us", "0")
    page.click("#panel .primary")
    assert "60000000" in page.inner_text("#report.error")
    assert page.evaluate("node('pace').op.periodic.period_us") == 10000
    page.click("#lang")
    assert "Period (µs)" in page.inner_text("#panel")
    page.fill("#timing_period_us", "10000")
    page.fill("#timing_offset_us", "3000")
    page.select_option("#waitMode", value="relative")
    page.click("#panel .primary")
    relative = run()
    assert relative["starts"] == [3000, 15000, 28000, 53000, 73000]
    assert relative["jitter"] == [2000, 3000, 15000, 10000]
    assert relative["max_jitter"] == [15000]
    assert relative["skipped"] == [0] * 5

    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    graph = json.loads(data)["graph"]
    assert next(n for n in graph["nodes"] if n["id"] == "pace")["op"]["periodic"]["mode"] == "relative"
    page.select_option("#example", label="bilingual")
    page.set_input_files("#file", {"name": "時間制御.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '時間制御'")
    assert run() == relative
    assert not errors, errors
    browser.close()
    print("OK: virtual timing modes, signed jitter, overruns, skipped periods, guards, save and reopen")
