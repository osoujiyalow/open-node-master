"""Offline project management and recovery with isolated browser storage."""
import json
from pathlib import Path
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML.read_bytes()
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1400, "height": 880})
    page.set_default_timeout(10000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept("計測テスト") if d.type == "prompt" else d.accept())
    # Provide a stable storage origin without a network request or local server.
    url = "https://onm.test/editor"
    page.route(url, lambda r: r.fulfill(body=html, content_type="text/html; charset=utf-8"))
    page.goto(url, timeout=60000)

    def upload(selector, data):
        page.set_input_files(selector, {"name": "実験.onm", "mimeType": "application/json", "buffer": data})

    def download(selector):
        with page.expect_download() as event:
            page.click(selector)
        return event.value.path().read_bytes()

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.query_selector("#report.error"), page.inner_text("#report")
        return page.evaluate("result.outputs")

    page.click("#treeRename")
    page.click("#front")
    page.fill('[data-input="command"] textarea', "校正")
    page.click("#dashApply")
    page.click("#diagram")
    page.wait_for_function("recoveryTimer===null && readRecovery().length>0")
    page.reload(timeout=60000)
    page.click("#treeRecoveryToggle")
    page.locator(".recoveryRestore").first.click()
    page.wait_for_function("!job && name === '計測テスト'")
    assert page.evaluate("result===null && dirty")
    assert run()["show_value"] == 22
    before = page.locator(".recoveryItem").count()
    page.locator(".recoveryDelete").first.click()
    assert page.locator(".recoveryItem").count() == before - 1
    page.click("#treeRecoveryToggle")
    page.select_option("#example", label="warmup")
    page.fill("#treeSearch", "昇温モデル")
    page.click('[data-tree-node="settled"]')
    assert page.evaluate("current().id==='heat' && selected.has('settled')")
    page.fill("#treeSearch", "")
    library = download('[data-tree-scope="2"] .tree-export')
    parsed = json.loads(library)
    assert parsed["graph"]["nodes"] == []
    assert {d["id"] for d in parsed["subgraphs"]} == {"heat", "approach", "setpoint"}
    page.select_option("#example", index=1)
    upload("#libraryFile", library)
    page.wait_for_function("defs().length===3")
    assert page.evaluate("!result && !nodes().length")
    page.click("#undo")
    assert page.evaluate("!defs().length")
    page.click("#redo")
    page.fill("#treeSearch", "heat")
    page.locator('.tree-call').first.click()
    assert page.evaluate("nodes()[0].op.call.id==='heat'")
    page.click("#undo")
    # Same identity, different contents. Never partially append.
    parsed["subgraphs"][0]["graph"]["nodes"][0]["label"] = "衝突"
    before = page.evaluate("str(project)")
    upload("#libraryFile", json.dumps(parsed).encode())
    page.wait_for_selector("#report.error")
    assert "ID" in page.inner_text("#report")
    assert page.evaluate("str(project)") == before
    upload("#file", (root / "examples/bilingual.onm").read_bytes())
    page.wait_for_function("name==='実験' && !job")
    assert page.evaluate("!result && project.schema_version===2")
    encoded = download("#save")
    assert json.loads(encoded)["schema_version"] == 2
    assert encoded.endswith(b"\n")
    upload("#file", encoded)
    page.wait_for_function("!job")
    assert download("#save") == encoded
    before = page.evaluate("str(project)")
    upload("#file", b'{"schema_version":99,"new":true}')
    page.wait_for_selector("#report.error")
    assert "VERSION" in page.inner_text("#report")
    assert page.evaluate("str(project)") == before
    assert page.evaluate("""() => {
      for (let n=0; n<7; n++){
        change(()=>node('gain').op.constant=n);
        flushRecovery()
      }
      const list = readRecovery()
      const original = Storage.prototype.setItem
      Storage.prototype.setItem=()=>{throw new DOMException('full','QuotaExceededError')}
      change(()=>node('gain').op.constant=88);flushRecovery()
      Storage.prototype.setItem=original
      return list.length===5 && str(list)===str(readRecovery()) && recoveryIssue==='quota'
    }""")
    assert not errors, errors
    print("OK: tree search, external definitions, conflict, migration, recovery, quota")
    browser.close()
