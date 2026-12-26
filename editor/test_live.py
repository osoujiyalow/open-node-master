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
    page.on("dialog",lambda d:d.accept())
    page.select_option("#example", label="synchronized")
    page.click("#check")
    page.wait_for_function("!job")
    assert page.is_hidden("#liveDAQ")
    page.click("#run")
    page.wait_for_function("!job || liveCSV.length>1")
    assert page.evaluate("!!job"),page.inner_text("#report")
    page.click("#run")
    assert page.get_attribute("#liveDAQ","data-state")=="partial"
    page.click("#run")
    page.wait_for_function("!job")
    assert page.get_attribute("#liveDAQ","data-state")=="complete",page.inner_text("#report")
    assert page.evaluate("result.outputs.samples")==400
    with page.expect_download() as file:
        page.click("#liveSave")
    lines=file.value.path().read_text().splitlines()
    assert len(lines)==601
    assert "0,ai0,0,5,0,V" in lines and "1,di0,0,10,0,bit" in lines
    page.click("#liveClose")
    page.select_option("#example",label="bilingual")
    page.click("#daqOpen")
    page.select_option("#daqPreset","timeout")
    page.click("#daqRun")
    page.click("#daqLink")
    page.click("#run")
    page.wait_for_function("!job")
    assert "TIMEOUT" in page.inner_text("#report"),page.inner_text("#report")
    assert page.evaluate("result===null")
    with page.expect_download() as file:
        page.click("#save")
    assert any("acquire" in n["op"] for n in json.loads(file.value.path().read_bytes())["graph"]["nodes"])
    assert not errors,errors
    print("OK: DAQ check, live frames, cancel, rerun, synchronous CSV, deadline suppression and persistence")
    browser.close()
