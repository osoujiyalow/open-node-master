"""Check declared input types against actual wire colors without running the draft."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def call(key, inputs, version=2):
    return {"id": key, "op": {"call": {"id": "計測", "version": version}}, "inputs": inputs}


doc = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 8}},
        {"id": "word", "op": {"constant": "温度"}},
        call("empty", []), call("match", ["seed"]), call("wrong", ["word"]),
        call("prior", [], 1),
        {"id": "out", "op": "display", "inputs": ["match"]},
    ]},
    "subgraphs": [
        {"id": "計測", "version": 1, "output": "sum", "graph": {"nodes": [
            {"id": "sample", "op": {"param": {"index": 0, "ty": {"scalar": "i8"}}}},
            {"id": "sum", "op": "add", "inputs": ["sample", "sample"]},
        ]}},
        {"id": "計測", "version": 2, "output": "sum", "graph": {"nodes": [
            {"id": "bias", "label": "補正 / Offset",
             "op": {"param": {"index": 1, "ty": "number", "default": 0}}},
            {"id": "sample", "label": "試料 / Sample",
             "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "sum", "op": "add", "inputs": ["sample", "bias"]},
        ]}},
    ],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors, workers = [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("worker", lambda _: workers.append(True))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("doc => load(doc, '端子の型')", doc)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, wire, result])")

    def terminal(key, selector):
        return page.locator(f'#nodes .node[data-id="{key}"] > .pin{selector}')

    def hint(key, index, dtype, *labels):
        pin = terminal(key, f'[data-index="{index}"]')
        pin.hover()
        expect(pin).to_have_attribute("data-port", "bias" if index else "sample")
        expect(pin).to_have_attribute("data-required", "false" if index else "true")
        title = pin.get_attribute("title")
        assert title.count(expected + " " + dtype) == 1, title
        assert all(label in title for label in labels), title
        expect(pin).to_have_attribute("aria-label", title)
        return pin

    for ty, label in [
        ("number", "f64"), ("bool", "bool"), ("text", "text"), ("array", "array<f64>"),
        ({"scalar": "u32"}, "u32"), ({"vector": "f64"}, "vector<f64>"),
        ({"tensor": {"rank": 3, "dtype": "i16"}}, "tensor<i16, 3>"),
        ({"tensor": {"rank": 0, "dtype": "u8"}}, None), ({"scalar": "f64"}, None),
        ({"scalar": "i8", "vector": "i8"}, None), (None, None), ("other", None),
    ]:
        assert page.evaluate("ty => declaredPinType(ty)", ty) == label
    before = snapshot()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        ja = lang == "ja"
        expected, missing, required, default = (("期待型", "未接続", "必須", "既定値") if ja else
                                                ("Expected", "Unconnected", "Required", "Default"))
        sample = "試料" if ja else "Sample"
        empty = hint("empty", 0, "f64", required, missing, sample)
        expect(empty).to_have_attribute("aria-invalid", "true")
        expect(empty).to_have_attribute("data-wire-kind", "unknown")
        optional = hint("match", 1, "f64", missing, "任意" if ja else "Optional", default + " 0", "補正" if ja else "Offset")
        assert optional.get_attribute("aria-invalid") is None
        prior = hint("prior", 0, "i8", required, missing)
        assert expected + " f64" not in prior.get_attribute("title")
        for key, source, kind, actual, color in (
            ("match", "seed", "number", "数値 (f64)" if ja else "Number (f64)", "rgb(33, 103, 176)"),
            ("wrong", "word", "text", "文字列" if ja else "Text", "rgb(176, 50, 120)"),
        ):
            pin = hint(key, 0, "f64", required, source, sample, actual)
            line = page.locator(f'#wires path[data-source="{source}"][data-target="{key}"][data-index="0"]')
            expect(line).to_have_css("stroke", color)
            for endpoint in (pin, terminal(source, ".out")):
                expect(endpoint).to_have_attribute("data-wire-kind", kind)
                expect(endpoint).to_have_css("background-color", color)
        assert expected not in terminal("match", ".out").get_attribute("title")
        assert snapshot() == before
    assert not errors and not workers, (errors, workers)
    browser.close()
    print("OK: ja/en expected call input types, defaults, version identity and actual wire colors")
