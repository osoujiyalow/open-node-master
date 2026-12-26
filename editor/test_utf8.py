"""Scenario 6 through the offline worker, including a bilingual save/reopen."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def vector(data):
    return {"dtype": "u8", "values": [str(byte) for byte in data]}


def expected(text):
    raw = text.encode("utf-8")
    return {
        "decoded": text,
        "characters": {"dtype": "u64", "value": str(len(text))},
        "size": {"dtype": "u64", "value": str(len(raw))},
        "emoji": text[1],
        "encoded": vector(text[1].encode("utf-8")),
        "first_byte": vector(raw[1:2]),
    }


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    def set_bytes(data):
        page.click('[data-id="raw"]')
        page.fill("#constantValue", json.dumps(list(data)))
        page.click("#panel .primary")
        assert page.evaluate("node('raw').op.constant") == vector(data)

    page.select_option("#example", label="utf8")
    for language, edited in [("ja", "Aあ😀"), ("en", "Ae\u0301")]:
        assert page.locator("html").get_attribute("lang") == language
        assert run() == expected("A😀B"), page.inner_text("#report")
        page.click("#front")
        raw = page.locator('[data-input="raw"] textarea')
        start = page.locator('[data-input="start"] textarea')
        history = "JSON.stringify([project, undo, redo, dirty])"
        before = page.evaluate(history)
        for action, invalid in [("#dashApply", "[256]"), ("#dashRun", "[1.5]")]:
            assert page.inner_text('[data-output="decoded"] output') == "A😀B"
            start.fill("0")
            raw.fill(invalid)
            page.click(action)
            assert page.evaluate("!job && result === null")
            assert page.evaluate(history) == before
            assert page.inner_text("#dashError").startswith("raw")
            assert raw.get_attribute("aria-invalid") == "true"
            assert raw.input_value() == invalid and start.input_value() == "0"
            assert page.locator(".dash-empty").count() == len(expected("A😀B"))
            assert page.inner_text(".dash-outputs [role=status]") == (
                "未実行" if language == "ja" else "Not run"
            )
            start.fill("1")
            raw.fill("[65,240,159,152,128,66]")
            assert run() == expected("A😀B")
            assert page.evaluate(history) == before
        page.click("#diagram")
        set_bytes([65, 255, 159, 152, 128, 66])
        assert run() is None
        assert page.evaluate("result === null")
        message = page.inner_text("#report.error")
        assert "[UTF8]" in message and "decode byte=1" in message, message
        assert "😀" not in message and "�" not in message
        set_bytes(edited.encode("utf-8"))
        assert run() == expected(edited), page.inner_text("#report")
        assert not page.query_selector("#report.error")
        if language == "ja":
            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            doc = json.loads(data.decode("utf-8"))
            assert doc["schema_version"] == 2
            nodes = {node["id"]: node for node in doc["graph"]["nodes"]}
            assert nodes["raw"]["op"]["constant"] == vector(edited.encode("utf-8"))
            assert nodes["slice"]["inputs"] == ["decode", "start", "count"]
            assert nodes["byte"]["inputs"] == ["raw", "start", "count"]
            page.click("#lang")
            page.set_input_files("#file", {
                "name": "文字位置.onm", "mimeType": "application/json", "buffer": data,
            })
            page.wait_for_function("!job && name === '文字位置'")
            assert run() == expected(edited), page.inner_text("#report")
            set_bytes("A😀B".encode("utf-8"))

    assert not errors, errors
    browser.close()
    print("OK: UTF-8 scalar and byte operations, error offset, recovery and bilingual reload")
