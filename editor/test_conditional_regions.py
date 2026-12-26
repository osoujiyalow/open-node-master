"""Check both kinds of lazy subgraph calls with the offline engine."""
from pathlib import Path
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
example = json.loads((root / "examples/conditional_regions.onm").read_text(encoding="utf-8"))

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1536, "height": 960})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.set_default_timeout(15000)

    def run(status, result):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"status": status, "result": result}, page.inner_text("#report")

    for lang in ["ja", "en"]:
        if lang == "en":
            page.click("#lang")
        page.select_option("#example", label="conditional_regions")
        run("測定中 / Running", 12)
        for key, expected in [("停止", "停止 / Stopped"), ("Start", "測定中 / Running"),
                              (" 測定開始", "不明 / Unknown"), ("測定開始", "測定中 / Running")]:
            page.evaluate("""key => change(() => {
                node('command').op.constant = key;
                node('scale').op.constant = 3;
            })""", key)
            run(expected, 4)
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        doc = json.loads(data)
        ops = {n["id"]: n["op"] for n in doc["graph"]["nodes"]}
        for n in example["graph"]["nodes"]:
            if n["id"] in ("mode", "guard"):
                assert ops[n["id"]] == n["op"]
        page.set_input_files("#file", {"name": "regions.onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("!job && name === 'regions'")
        run("測定中 / Running", 4)
        assert page.evaluate("typeOf(project,'mode')") == "text"
        assert page.evaluate("typeOf(project,'guard')") == "number"
        assert page.evaluate("loopBodyUses(lookup({id:'start',version:1}))") == 2
        page.locator('#nodes [data-id="mode"]').click()
        pick = page.locator("#branchTarget")
        assert pick.locator("option").count() == 5
        assert "測定開始" in pick.inner_text()
        pick.select_option(index=4)
        page.click("#openBranchTarget")
        assert page.evaluate("current().id") == "unknown"
    assert not errors, errors
    browser.close()
print("OK: bilingual conditional regions, lazy divide, text keys, shared refs, save and reopen")
