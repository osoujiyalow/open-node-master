"""Subgraph libraries carry the exact dependency closure's canvas layout."""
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


def key(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def definition(name, version, op):
    return {"id": name, "version": version, "output": "out", "stop": None,
            "graph": {"nodes": [
                {"id": "in", "op": op},
                {"id": "out", "op": "add", "inputs": ["in", "in"]},
            ]}}


ref = {"id": "依存先", "version": 2}
root = definition("計算", 1, {"call": ref})
child = definition("依存先", 2, {"constant": 1})
other = definition("依存先", 1, {"constant": 3})
a, b, c = key({"id": "計算", "version": 1}), key(ref), key({"id": "依存先", "version": 1})
edge = key(["in", "out", 1])


def layout(keys, offset):
    return {
        "onm3": {k: {"in": {"x": 12, "y": offset}} for k in keys},
        "annotations": {k: [{"id": "注釈", "text": f"測定 {offset} · {k}", "x": 20, "y": 280}]
                        for k in keys},
        "wireRoutes": {k: {edge: [{"x": 220, "y": offset}]} for k in keys},
    }


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(bundle.read_text(encoding="utf-8"), timeout=60000)

    def load(definitions, data):
        page.evaluate("p => load(p,'library')", {
            "schema_version": 2, "graph": {"nodes": []}, "subgraphs": definitions, "layout": data,
        })

    def upload(doc):
        page.set_input_files("#libraryFile", {
            "name": "計算.onm", "mimeType": "application/json", "buffer": key(doc).encode(),
        })
        page.wait_for_function("defs().length === 2")

    load([root, child, other], {**layout(["main", a, b, c], 80), "preferences": {"theme": "test"}})
    with page.expect_download() as download:
        page.click('[data-tree-scope="1"] .tree-export')
    library = json.loads(download.value.path().read_bytes())
    assert len(library["subgraphs"]) == 2
    assert library["layout"] == layout([a, b], 80)

    # An incoming file may also contain stale, unrelated or project-level entries.
    load([], {"preferences": {"theme": "keep"}})
    library["layout"] = {**layout(["main", a, b, c], 80), "preferences": {"theme": "ignore"}}
    upload(library)
    expected = {**layout([a, b], 80), "preferences": {"theme": "keep"}}
    assert page.evaluate("project.layout") == expected
    page.click("#undo")
    assert page.evaluate("project.layout") == {"preferences": {"theme": "keep"}}
    page.click("#redo")
    assert page.evaluate("project.layout") == expected
    for i in (1, 2):
        page.click(f'[data-tree-scope="{i}"] .tree-open')
        assert "測定 80" in page.inner_text("#annotations")
        assert page.locator('#wires .routed[data-input-index="1"]').count() == 1
        assert page.locator('#wires .routed[data-input-index="0"]').count() == 0

    # Reusing the same definition must never replace the destination's layout.
    page.click("#lang")
    local = layout(["main", b], 150)
    load([child], local)
    upload(library)
    for field, entries in layout([a], 80).items():
        local[field].update(entries)
    assert page.evaluate("project.layout") == local
    assert not errors, errors
    browser.close()
print("OK: per-version library layout, transitive routes, UTF-8 annotations, reuse and undo")
