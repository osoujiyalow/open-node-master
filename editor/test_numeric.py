"""Typed editing, arithmetic, exact casts and JSON round trips in the offline UI."""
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
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="numeric")
    expected = {"promoted": {"dtype": "i16", "value": "254"},
                "counter": {"dtype": "u64", "value": "18446744073709551615"},
                "rounded": {"dtype": "i8", "value": "2"}}
    assert run() == expected, page.inner_text("#report")
    assert page.evaluate("typeOf(current(),'total')") == {"scalar": "i16"}
    page.click('[data-id="wide"]')
    assert page.input_value("#constantValue") == expected["counter"]["value"]
    page.fill("#constantValue", "18446744073709551616")
    page.click(".primary")
    assert page.evaluate("node('wide').op.constant") == expected["counter"]
    page.fill("#constantValue", "9007199254740993")
    page.click(".primary")
    page.click("#lang")
    page.click('[data-id="cast"]')
    page.select_option("#castRounding", index=0)
    page.click(".primary")
    assert not run()
    assert "INEXACT" in page.inner_text("#report")
    page.select_option("#castRounding", index=1)
    page.click(".primary")
    expected["counter"]["value"] = "9007199254740993"
    assert run() == expected, page.inner_text("#report")
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    wide = next(n for n in json.loads(data)["graph"]["nodes"] if n["id"] == "wide")
    assert wide["op"]["constant"] == expected["counter"]
    page.set_input_files("#file", {"name": "型.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '型'")
    assert run() == expected
    page.click("#bridgeOpen")
    page.set_input_files("#bridgeFile", html.parents[1] / "examples/bridge/counter.csv")
    page.click("#bridgeLoad")
    page.wait_for_function("name === 'counter-bridge'")
    values = ["9007199254740993", "18446744073709551615"]
    assert run()["show_value0"] == {"dtype": "u64", "values": values}
    page.click("#report button")
    field = page.locator('[data-input="value0"] textarea')
    assert json.loads(field.input_value()) == values
    values[0] = "9007199254740995"
    field.fill(json.dumps(values))
    page.click("#dashRun")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs.show_value0.values") == values
    page.click("#diagram")
    page.click("#bridgeOpen")
    page.click("#bridgeCurrent")
    with page.expect_download() as csv:
        page.click("#bridgeCsv")
    raw = csv.value.path().read_text(encoding="utf8")
    assert all(v in raw for v in values) and raw.count(",u64,") == 2
    assert not errors, errors
    browser.close()
    print("OK: mixed addition, u64 validation, cast modes, save, reopen, dashboard and CSV export")
