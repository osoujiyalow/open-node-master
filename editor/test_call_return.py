"""Return to the precise subgraph call site, including repeated and nested calls."""
from copy import deepcopy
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


def call(key, target="測定", version=2):
    return {"id": key, "op": {"call": {"id": target, "version": version}}, "inputs": ["x"]}


param = {"id": "x", "op": {"param": {"index": 0, "ty": "number"}}}
versions = [{"id": "測定", "version": v, "output": "value", "graph": {"nodes": [
    param, {"id": "offset", "op": {"constant": v}},
    {"id": "value", "op": "add", "inputs": ["x", "offset"]},
]}} for v in (1, 2)]
project = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "x", "op": {"constant": 40}},
        call("old", version=1), call("first"), call("second"), call("outer", "集計", 7),
        {"id": "oldValue", "op": "display", "inputs": ["old"]},
        {"id": "newValue", "op": "display", "inputs": ["outer"]},
    ]},
    "subgraphs": [*versions, {"id": "集計", "version": 7, "output": "second",
                             "graph": {"nodes": [param, call("second")]}}],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    frame = page.locator("#frameBar.callFrame")
    back = frame.locator("#frameBack")

    def load(doc):
        page.evaluate("doc => load(doc, '呼出位置')", doc)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def inside(key, index):
        expect(frame).to_be_visible()
        expect(frame.locator(".frameRow b")).to_contain_text(key)
        target = project["subgraphs"][index - 1]
        expect(frame.locator(".frameRow small")).to_contain_text(
            f'{target["id"]} @{target["version"]}')
        assert page.evaluate("scope") == index
        assert snapshot() == before

    def return_to(key, index=0):
        back.click()
        assert page.evaluate("[scope, [...selected]]") == [index, [key]]
        expect(page.locator("#nodes .node.selected")).to_have_count(1)
        expect(card(key)).to_be_focused()
        target, area = card(key).bounding_box(), page.locator("#canvas").bounding_box()
        for axis, size in (("x", "width"), ("y", "height")):
            assert area[axis] <= target[axis] + target[size]/2 <= area[axis] + area[size]
        if not index:
            expect(frame).to_have_count(0)
        assert snapshot() == before

    def menu_open(key):
        card(key).click(button="right")
        page.click('#menu [data-action="open"]')

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"oldValue": 41, "newValue": 42}, page.inner_text("#report")

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", language)
        load(project)
        before = snapshot()
        run()
        card("old").dblclick()
        inside("old", 1)
        expect(back).to_contain_text("メイン" if language == "ja" else "Main")
        search = page.locator("#search")
        search.dispatch_event("compositionstart")
        back.click()
        inside("old", 1)
        search.dispatch_event("compositionend")
        return_to("old")
        page.click("#out")
        camera = page.evaluate("[scale, dx, dy]")
        menu_open("first")
        inside("first", 2)
        return_to("first")
        assert page.evaluate("[scale, dx, dy]") == camera
        card("second").click()
        page.locator("#panel").get_by_role("button", name="↗ 測定", exact=True).click()
        inside("second", 2)
        return_to("second")

        # The child also contains a call named second. Return one frame at a time.
        card("outer").dblclick()
        inside("outer", 3)
        menu_open("second")
        inside("second", 2)
        expect(back).to_contain_text("集計 @7")
        return_to("second", 3)
        inside("outer", 3)
        return_to("outer")
        run()
        assert snapshot() == before

        # An explicit scope change must discard the old return destination.
        card("second").dblclick()
        inside("second", 2)
        page.select_option("#where", index=1)
        expect(frame).to_have_count(0)
        assert page.evaluate("scope") == 1 and snapshot() == before

    # Ambiguous draft identities cannot be safely resolved by choosing the first one.
    for duplicate in ("definition", "caller"):
        bad = deepcopy(project)
        if duplicate == "definition":
            bad["subgraphs"].append(deepcopy(versions[1]))
        else:
            bad["graph"]["nodes"].append(call("first"))
        load(bad)
        before = snapshot()
        card("first").last.dblclick()
        expect(frame).to_have_count(0)
        assert page.evaluate("scope") == 0 and snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en call navigation by card, menu and inspector, versioned return, IME and ambiguity")
