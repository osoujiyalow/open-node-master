"""Inspect versioned subgraph terminals without changing or executing the graph."""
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

project = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 8}},
        {"id": "invoke", "op": {"call": {"id": "処理", "version": 2}}, "inputs": ["seed"]},
        {"id": "empty", "op": {"call": {"id": "処理", "version": 2}}, "inputs": []},
        {"id": "prior", "op": {"call": {"id": "処理", "version": 1}}, "inputs": ["seed"]},
        {"id": "out", "op": "display", "inputs": ["invoke"]},
    ]},
    "subgraphs": [
        {"id": "処理", "version": 1, "output": "legacy", "graph": {"nodes": [
            {"id": "old", "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "legacy", "op": "add", "inputs": ["old", "old"]},
        ]}},
        {"id": "処理", "version": 2, "output": "corrected", "graph": {"nodes": [
            # Intentionally declared in reverse order. Zero is a valid default.
            {"id": "bias", "label": "補正 / Offset",
             "op": {"param": {"index": 1, "ty": "number", "default": 0}}},
            {"id": "sample", "label": "入力値 / Reading",
             "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "corrected", "op": "add", "inputs": ["sample", "bias"]},
        ]}},
    ],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("doc => load(doc, '呼出端子')", project)
    menu = page.locator("#menu")
    help_item = menu.locator('[data-action="port-help"]')
    dialog = page.locator("#portHelpDialog")
    info = dialog.locator("#portHelpText")

    def node(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def pin(key, index):
        return node(key).locator(f'> .pin[data-index="{index}"]')

    def output(key):
        return node(key).locator("> .pin.out")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty, wire, result])")

    def check_terminal(item, port, required=None):
        expect(item).to_have_attribute("data-port", port)
        if required is not None:
            expect(item).to_have_attribute("data-required", "true" if required else "false")
        title = item.get_attribute("title")
        assert port in title and port in item.get_attribute("aria-label"), (port, title)
        return title

    def verify_pins():
        req = check_terminal(pin("invoke", 0), "sample", True)
        opt = check_terminal(pin("invoke", 1), "bias", False)
        assert required in req and "seed" in req, req
        assert default in opt and "0" in opt, opt
        assert ("入力値" if lang == "ja" else "Reading") in req
        assert ("補正" if lang == "ja" else "Offset") in opt
        check_terminal(output("invoke"), "corrected")
        check_terminal(pin("prior", 0), "old", True)
        check_terminal(output("prior"), "legacy")
        expect(node("prior").locator("> .pin[data-index]")).to_have_count(1)
        expect(page.locator("#nodes .pin.requiredMissing")).to_have_count(1)
        missing = pin("empty", 0)
        assert missing.evaluate("el => el.classList.contains('requiredMissing')")
        expect(missing).to_have_attribute("aria-invalid", "true")
        assert required in check_terminal(missing, "sample", True)
        assert default in check_terminal(pin("empty", 1), "bias", False)
        assert pin("empty", 1).get_attribute("aria-invalid") is None
        assert pin("invoke", 0).get_attribute("aria-invalid") is None

    def help_from(target, current=True):
        target.click(button="right")
        expect(help_item).to_be_visible()
        help_item.click()
        expect(dialog).to_be_visible()
        expect(info).to_contain_text("corrected" if current else "legacy", timeout=15000)
        body = info.text_content()
        if current:
            assert required in body and default in body and "legacy" not in body
            assert body.index("sample") < body.index("bias") < body.index("corrected")
        else:
            assert "old" in body and "sample" not in body and "bias" not in body
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        assert snapshot() == before and page.evaluate("!job && !result")

    before = snapshot()
    for lang, required, default in (("ja", "必須", "既定値"), ("en", "Required", "Default")):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        verify_pins()
        page.dispatch_event("#search", "compositionstart")
        pin("invoke", 0).click(button="right")
        expect(menu).to_be_hidden()
        expect(dialog).to_be_hidden()
        page.dispatch_event("#search", "compositionend")

        help_from(node("invoke").locator(".nodeTitle"))
        help_from(pin("empty", 0))
        help_from(output("prior"), current=False)
        node("seed").click(button="right")
        expect(menu).to_be_visible()
        expect(help_item).to_have_count(0)
        page.keyboard.press("Escape")
        page.click("#split")
        verify_pins()
        page.click("#front")
        page.click("#diagram")
        verify_pins()
        assert snapshot() == before

    # A real wire repairs the empty required pin. The optional input stays omitted.
    output("seed").click()
    pin("empty", 0).click()
    expect(page.locator("#nodes .pin.requiredMissing")).to_have_count(0)
    assert page.evaluate("node('empty').inputs") == ["seed"]
    assert pin("empty", 0).get_attribute("aria-invalid") is None
    page.click("#undo")
    assert page.evaluate("project") == project
    verify_pins()
    # Do not silently bind an ambiguous reference to the first matching version.
    project["subgraphs"][0]["version"] = 2
    page.evaluate("doc => load(doc, '重複')", project)
    expect(node("invoke").locator("> .pin[data-port]")).to_have_count(0)
    node("invoke").click(button="right")
    expect(menu).to_be_visible()
    expect(help_item).to_have_count(0)
    page.keyboard.press("Escape")
    assert not errors, errors
    browser.close()
    print("OK: ja/en subgraph pins, required and default inputs, versions, IME, port help and undo")
