"""Scenario 12.2. Arithmetic inlets describe their role and the actual wired type."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML
operations = ("add", "subtract", "multiply", "divide")
values = {"a": 12, "b": 2, "note": "測定開始", "typed": {"dtype": "u8", "value": "12"}}
nodes = [{"id": key, "op": {"constant": value}} for key, value in values.items()]
positions = {key: {"x": 0, "y": i * 160} for i, key in enumerate(values)}
for row, op in enumerate(operations):
    nodes.append({"id": op, "op": op})
    nodes.append({"id": "out_" + op, "op": "display", "inputs": [op]})
    positions[op] = {"x": 300, "y": row * 160}
    positions["out_" + op] = {"x": 600, "y": row * 160}
doc = {"schema_version": 2, "graph": {"nodes": nodes}, "subgraphs": [],
       "layout": {"onm3": {"main": positions}}}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def inlet(op, index):
        return page.locator(f'#nodes .node[data-id="{op}"] > .pin[data-index="{index}"]')

    def wire(source, op, index):
        page.locator(f'#nodes .node[data-id="{source}"] > .pin.out').click()
        inlet(op, index).click()
        expect(page.locator(f'#wires path[data-source="{source}"][data-target="{op}"]'
                            f'[data-index="{index}"]')).to_have_count(1)

    def hint(op, index, source=None):
        pin = inlet(op, index)
        if op == "divide":
            roles = ("被除数", "除数") if ja else ("Dividend", "Divisor")
        else:
            roles = ("左の値", "右の値") if ja else ("Left operand", "Right operand")
        kind = "unknown" if source is None else "text" if source == "note" else "number"
        expect(pin).to_have_attribute("data-wire-kind", kind)
        if source is None:
            actual = "未接続" if ja else "Unconnected"
        elif source == "note":
            actual = "文字列" if ja else "Text"
        else:
            dtype = "u8" if source == "typed" else "f64"
            actual = ("数値" if ja else "Number") + f" ({dtype})"
        title = pin.get_attribute("title")
        assert pin.get_attribute("aria-label") == title, (op, index, title)
        for token in (roles[index], "要求型 数値" if ja else "Expected numeric",
                      "入力" if ja else "Input", actual):
            assert token in title, (op, index, token, title)
        if source == "note":
            assert "note" in title
        if source == "typed":
            assert "f64" not in title
        if ja and op == "divide" and index == 1:
            assert "被除数" not in title

    for lang in ("ja", "en"):
        ja = lang == "ja"
        if not ja:
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '四則演算 / Arithmetic')", doc)
        for op in operations:
            for index in (0, 1):
                hint(op, index)
            for index, source in enumerate(("a", "b")):
                wire("note", op, index)
                hint(op, index, "note")
                wire(source, op, index)
                hint(op, index, source)
            hint(op, 0, "a")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {
            "out_add": 14, "out_subtract": 10, "out_multiply": 24, "out_divide": 6,
        }, page.inner_text("#report")
        # The numeric requirement is not tied to the f64 used above.
        wire("typed", "add", 0)
        hint("add", 0, "typed")
        page.click("#undo")
        hint("add", 0, "a")

    assert not errors, errors
    browser.close()
    print("OK: ja/en arithmetic pin roles, expected numeric and actual type, repair, run and undo")
