"""Mark only confirmed arithmetic input failures from offline Rust validation."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def graph(op, left, right):
    return {"nodes": [
        {"id": "左", "op": {"constant": left}},
        {"id": "右", "op": {"constant": right}},
        {"id": "計算", "op": op, "inputs": ["左", "右"]},
        {"id": "out", "op": "display", "inputs": ["計算"]},
    ]}


def doc(op, left, right):
    return {"schema_version": 2, "layout": {}, "graph": graph(op, left, right), "subgraphs": []}


def integer(dtype):
    return {"dtype": dtype, "value": "1"}


def definition(version, right):
    body = graph("add", 1, right)
    body["nodes"].pop()
    return {"id": "演算", "version": version, "graph": body, "output": "計算"}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    wires = page.locator("#wires path.wireIssue")
    pins = page.locator("#nodes .pin.wireIssue")
    invalid = page.locator('#nodes .pin[aria-invalid="true"]')
    report = page.locator("#report")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def load(document):
        page.evaluate("doc => load(doc, '型を検証')", document)

    def check(code=None):
        before = snapshot()
        page.click("#check")
        page.wait_for_function("!job")
        assert snapshot() == before
        if code:
            expect(report).to_contain_text(code)
            assert page.evaluate("result === null")
        else:
            assert page.evaluate("result?.valid && !result.trace"), report.inner_text()

    def marked(*indexes, code="TYPE"):
        expect(wires).to_have_count(len(indexes))
        expect(pins).to_have_count(len(indexes))
        expect(invalid).to_have_count(len(indexes))
        for index in indexes:
            source = ("左", "右")[index]
            line = page.locator(f'#wires path.wireIssue[data-source="{source}"]'
                                f'[data-target="計算"][data-index="{index}"]')
            pin = page.locator(f'#nodes .node[data-id="計算"] > .pin.wireIssue[data-index="{index}"]')
            expect(line).to_have_count(1)
            expect(pin).to_have_attribute("aria-invalid", "true")
            expect(line).to_have_attribute("data-wire-issue", code)
            expect(line).to_have_css("stroke", "rgb(179, 42, 69)")
            expect(pin).to_have_attribute("data-wire-issue", code)
            label = line.locator("title").text_content()
            slot = "入力 " if page.locator("html").get_attribute("lang") == "ja" else "Input "
            assert f"[{code}]" in label and f"{slot}{index + 1}" in label
            assert source in label and "計算" in label
            assert label in pin.get_attribute("title") and label in pin.get_attribute("aria-label")

    # Type hints alone are not validation. The other numeric input stays valid.
    load(doc("add", 1, "温度"))
    marked()
    check("TYPE")
    marked(1)
    page.click("#in")
    marked(1)
    page.evaluate("change(() => { node('右').op.constant = 3; })")
    marked()
    check()
    marked()
    page.click("#undo")
    marked()
    check("TYPE")
    marked(1)
    page.click("#redo")
    marked()

    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    load(doc("divide", 12, "停止"))
    check("TYPE")
    marked(1)
    load(doc("divide", integer("i64"), 2))
    check("PROMOTION")
    marked(0, 1, code="PROMOTION")
    for index in (0, 1):
        assert "i64 / f64" in pins.nth(index).get_attribute("title")
    load(doc("divide", integer("u8"), 2))
    check()
    marked()
    load(doc("subtract", "not a number", 2))
    marked()
    check("TYPE")
    marked(0)
    load(doc("multiply", [1], False))
    check("TYPE")
    marked(0, 1)
    load(doc("multiply", integer("i64"), integer("u64")))
    marked()
    check("PROMOTION")
    marked(0, 1, code="PROMOTION")
    # A valid mixed integer pair must not be flagged merely for differing types.
    load(doc("multiply", integer("i16"), integer("u16")))
    check()
    marked()

    # Do not reuse an unrelated validation failure as a type mismatch.
    missing = doc("add", 1, 2)
    missing["graph"]["nodes"][2]["inputs"].pop()
    load(missing)
    check("ARITY")
    marked()

    # Main and both versions use the same node IDs and input slots. The
    # validation failure occurs only in version 2, even when inspecting Main.
    versions = doc("add", 2, 3)
    versions["subgraphs"] = [definition(1, 2), definition(2, "文字")]
    load(versions)
    check("TYPE")
    for index in (0, 1, 2, 1, 2):
        page.select_option("#where", index=index)
        if index == 2:
            marked(1)
        else:
            marked()
    load(versions)
    page.select_option("#where", index=2)
    marked()
    # No display can unambiguously represent a duplicated definition key.
    versions["subgraphs"][0]["version"] = 2
    load(versions)
    page.click("#check")
    page.wait_for_function("!job")
    expect(page.locator("#report.error")).to_be_visible()
    for index in (0, 1, 2):
        page.select_option("#where", index=index)
        marked()
    assert not errors, errors
    browser.close()
    print("OK: ja/en arithmetic wire issues, exact slots, promotion, versions and edit history")
