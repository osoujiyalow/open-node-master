"""Detached WASM acquisition and insertion of ordinary ONM arrays."""
import json
import shutil

from playwright.sync_api import sync_playwright, expect

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1360, "height": 820})
    page.set_default_timeout(30000)
    expect.set_options(timeout=30000)
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    html = DEFAULT_HTML
    page.route("https://onm.test/editor", lambda route: route.fulfill(body=html.read_bytes(), content_type="text/html; charset=utf-8"))
    page.goto("https://onm.test/editor")
    before = page.evaluate("str(project)")
    page.click("#daqOpen")
    page.select_option("#daqPreset", "timeout")
    page.click("#daqRun")
    expect(page.locator("#daqStatus")).to_contain_text("期限切れ")
    expect(page.locator("#daqInsert")).to_be_disabled()
    with page.expect_download() as file:
        page.click("#daqSave")
    record = json.loads(file.value.path().read_bytes())
    assert record["rows"] == [[1], [2]] and record["state"] == "released"
    assert page.evaluate("str(project)") == before
    page.select_option("#daqPreset", "analog")
    page.fill("#daqHz", "0")
    page.click("#daqRun")
    expect(page.locator("#daqStatus")).to_contain_text("DAQ")
    expect(page.locator("#daqSave")).to_be_disabled()
    page.fill("#daqHz", "1000")
    page.click("#daqRun")
    expect(page.locator("#daqStatus")).to_contain_text("完了")
    page.click("#daqInsert")
    page.click("#run")
    page.wait_for_function("!job")
    assert not page.query_selector("#report.error"), page.inner_text("#report")
    assert page.evaluate("Object.values(result.outputs).filter(x=>Array.isArray(x)&&x.length===128).length") == 2
    page.click("#undo")
    assert page.evaluate("str(project)") == before
    page.click("#lang")
    page.click("#daqOpen")
    page.select_option("#daqPreset", "digital")
    page.click("#daqRun")
    expect(page.locator("#daqHistory")).to_contain_text("Ignored edges 1")
    assert not errors, errors
    print("OK: offline DAQ, timeout, invalid rate, array insertion, execution, undo and retrigger")
    browser.close()
