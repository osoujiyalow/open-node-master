"""Preserve Japanese case keys and reject mixed output types in offline Chromium."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


bundle = (Path(sys.argv[1]) if len(sys.argv) > 1 else
          DEFAULT_HTML)


def u8(value):
    return {"dtype": "u8", "value": str(value)}


# These keys look identical in a textarea. HTML normalizes all line endings to LF.
keys = ["測定" + sep + "開始" for sep in ("\r\n", "\n", "\r")]
case = {"arms": {key: u8(i) for i, key in enumerate(keys, 1)}, "default": u8(0)}
doc = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "source", "op": {"constant": keys[0]}},
        {"id": "branch", "op": {"case": case}, "inputs": ["source"]},
        {"id": "out", "op": "display", "inputs": ["branch"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {
        "source": {"x": 20, "y": 80}, "branch": {"x": 260, "y": 80},
        "out": {"x": 500, "y": 80},
    }}},
}
branch = '#nodes [data-id="branch"]'
apply = "#panel .primary"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(bundle.read_text(encoding="utf-8"), timeout=60000)

    def open_file(name, data):
        page.set_input_files("#file", {
            "name": name + ".onm", "mimeType": "application/json", "buffer": data,
        })
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def reject(field, invalid, button, *, missing=False):
        snapshot = "JSON.stringify([project, undo, redo, dirty])"
        before = page.evaluate(snapshot)
        original = field.input_value()
        field.fill(invalid)
        page.click(button)
        assert page.evaluate(snapshot) == before
        message = page.inner_text("#report.error")
        ja = page.locator("html").get_attribute("lang") == "ja"
        if missing:
            expected = ("未設定の項目に値を指定するか、既定値を設定してください。" if ja
                        else "Specify every missing case or provide a default.")
        else:
            expected = "全出力の型を統一してください" if ja else "Use one value type for all outputs"
        assert expected in message, message
        field.fill(original)

    def check_case():
        assert page.evaluate("node('branch').op.case") == case
        assert run() == {"out": u8(1)}

    open_file("改行", json.dumps(doc, ensure_ascii=False).encode("utf-8"))
    check_case()
    for frame in (False, True):
        if frame:
            page.click("#lang")
            page.dblclick(branch)
            root, button = "#caseFrame", "#frameApply"
        else:
            page.click(branch)
            root, button = "#panel", apply
        assert page.locator(root + " .key").count() == len(keys)
        # Applying untouched values must keep CRLF, LF and CR distinct.
        page.click(button)
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        check_case()
        if frame:
            page.dblclick(branch)
        else:
            page.click(branch)
        arm = page.locator(root + " .val").first
        for invalid in ('"計測中"', '{"dtype":"i8","value":"1"}', '{"dtype":"u8","values":["1"]}'):
            reject(arm, invalid, button)
        if frame:
            reject(page.locator("#caseDefault"), "false", button)
        page.click(button)
        check_case()

    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    saved_nodes = {n["id"]: n for n in json.loads(data)["graph"]["nodes"]}
    assert saved_nodes["branch"]["op"]["case"] == case
    open_file("再読込", data)
    check_case()

    page.select_option("#example", label="enumeration")
    assert run()["output"] == 42
    page.click(branch)
    arm = page.locator('#enumArms [data-arm-id="2"] input')
    default = page.locator("#enumDefault")
    reject(arm, '"計測中"', apply)
    reject(default, "true", apply)
    default.fill("")
    reject(arm, "[42]", apply)
    reject(arm, "", apply, missing=True)
    for literal in ('{"dtype":"u8","value":" 1 "}', '{"dtype":"u8","values":["1 "]}'):
        assert page.evaluate("""literal => {
            try { caseArmValue(literal); return false; }
            catch { return true; }
        }""", literal)
    arm.fill("73")
    page.click(apply)
    assert run()["output"] == 73
    page.click("#undo")
    assert run()["output"] == 42
    assert not errors, errors
    browser.close()
    print("OK: Japanese CRLF/LF/CR case keys, typed arms, frame and enum validation")
