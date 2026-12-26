"""Offline measurement preview, migration and channel export."""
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
    root=html.parent.parent/"examples/bridge"
    page.click("#bridgeOpen")
    page.click("#bridgeSample")
    expect(page.locator("#bridgePreview")).to_contain_text("電圧")
    expect(page.locator("#bridgePreview")).to_contain_text("500")
    page.click("#bridgeLoad")
    expect(page.locator("#bridgeBox")).to_be_hidden()
    assert page.evaluate("result===null && dirty")
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs.show_time0")==[0,500,1000]
    assert page.evaluate("result.outputs.show_value1")==[23.1,23.3,23.4]
    page.click("#bridgeOpen")
    page.click("#bridgeCurrent")
    with page.expect_download() as f:
        page.click("#bridgeCsv")
    assert "電圧,1,500,2,mV" in f.value.path().read_text()
    before=page.evaluate("str(project)")
    def upload(name,raw):
        return dict(name=name,mimeType="application/octet-stream",buffer=raw)
    page.set_input_files("#bridgeFile",[upload("migration.nodes.txt",(root/"migration.nodes.txt").read_bytes()),upload("実験.vi",b"dummy"),upload("broken.csv",b"time_ms,x\n1,bad"),upload("data.csv",(root/"synchronized.csv").read_bytes())])
    expect(page.locator("#bridgePreview")).to_contain_text("400")
    with page.expect_download() as f:
        page.click("#bridgeReport")
    report=json.loads(f.value.path().read_bytes())
    assert [r["status"] for r in report]==["inventory","review","review","ready"],report
    assert report[0]["functions"][0]["candidates"]==["add"]
    assert report[0]["functions"][-1]["status"]=="manual"
    assert page.evaluate("str(project)")==before
    page.set_input_files("#bridgeFile", [upload("精度.tsv", b"time_ms\tx\n0\t9007199254740993\n")])
    expect(page.locator("#bridgeList")).to_contain_text("PRECISION")
    expect(page.locator("#bridgeLoad")).to_be_disabled()
    expect(page.locator("#bridgeCsv")).to_be_disabled()
    assert page.evaluate("str(project)")==before
    page.click("#bridgeClose")
    page.click("#lang")
    page.click("#bridgeOpen")
    expect(page.locator("#bridgeBox")).to_contain_text("Measurement bridge")
    assert not errors,errors
    print("OK: preview, Japanese import, time and value arrays, CSV export, migration inventory, EN")
    browser.close()
