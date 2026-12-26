"""ED-020: preserve the array input when extracting a virtual DAQ consumer."""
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
    page.on("dialog", lambda d: d.accept("個数") if d.type == "prompt" else d.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def check():
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.samples") == 400, page.inner_text("#report")
        page.click("#liveClose")
        return page.evaluate("result.outputs")

    page.select_option("#example", label="synchronized")
    check()
    page.click('[data-id="count"]', button="right")
    page.click('#menu [data-action="extract"]')
    check()
    assert page.is_hidden("#liveDAQ")
    outputs = run()

    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    doc = json.loads(data)
    main = {n["id"]: n for n in doc["graph"]["nodes"]}
    assert "acquire" in main["source0"]["op"]
    assert main["count"]["inputs"] == ["source0"]
    assert main["samples"]["inputs"] == ["count"]
    sub, = doc["subgraphs"]
    assert main["count"]["op"]["call"] == {"id": "個数", "version": sub["version"]}
    assert sub["id"] == "個数" and sub["output"] == "count"
    body = {n["id"]: n for n in sub["graph"]["nodes"]}
    param, = body["count"]["inputs"]
    assert body[param]["op"]["param"]["ty"] == "array"

    page.select_option("#example", label="bilingual")
    page.set_input_files("#file", {"name": "抽出.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '抽出'")
    check()
    assert run() == outputs
    assert not errors, errors
    browser.close()
    print("OK: DAQ array parameter, 400 samples, saved wiring and identical outputs after reload")
