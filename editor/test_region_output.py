"""Choose the output of an expanded private branch or sequence step, offline."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
    from .region_fixture import fixture
else:
    from bundle_path import DEFAULT_HTML
    from region_fixture import fixture

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="region"]')
    pane = card.locator(".branchDiagram")
    output = card.locator(".regionOutput")
    result = pane.locator(".branchBodyNode.branchResult")

    def source(key):
        return pane.locator(f'.innerOutput[data-body-id="{key}"]')

    def show(v):
        if kind == "sequence":
            if pane.is_visible():
                card.locator(".sequenceOverview").click()
            step = "0" if v == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{step}"]').click()
        else:
            card.locator(".branchChoice").select_option(index=v - 1)
        expect(result).to_be_visible()
        assert f"処理 @{v}" in result.get_attribute("title")

    def load(doc):
        page.evaluate("doc => load(doc, '領域の出力 / Region output')", doc)
        card.locator(".loopExpand").click()
        show(version)
        page.evaluate("selected = new Set(['region'])")
        expect(output).to_be_hidden()

    def snapshot():
        return page.evaluate("str([project, scope, wire, frameTrail(), undo, redo, dirty])")

    def run(value):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": value}, page.inner_text("#report")

    def drag_to_output():
        pin = source("補正")
        pin.hover()
        box = pin.bounding_box()
        page.mouse.down()
        page.mouse.move(box["x"] + box["width"] + 10, box["y"])
        expect(output).to_be_visible()
        box = output.bounding_box()
        page.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2, steps=5)
        expect(page.locator(".innerDragPreview")).to_be_visible()
        page.mouse.up()

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, version in (("branch", 1), ("text_branch", 2), ("sequence", 1)):
            original = fixture(kind)
            load(original)
            expect(result).to_have_attribute("data-body-id", "sum")
            before = snapshot()
            # Same output and incompatible type must not create a history entry.
            for key in ("sum", "flag"):
                source(key).click()
                if output.is_visible() and output.is_enabled():
                    output.click()
                assert snapshot() == before
                if source(key).get_attribute("aria-pressed") == "true":
                    source(key).click()
                expect(output).to_be_hidden()

            source("補正").click()
            expect(output).to_be_visible()
            page.dispatch_event("#search", "compositionstart")
            output.click()
            page.dispatch_event("#search", "compositionend")
            assert snapshot() == before
            if not output.is_visible():
                source("補正").click()
            output.evaluate("b => window.oldOutput = b")
            show(3 - version)
            # The other definition has the very same node IDs.
            source("補正").click()
            if kind == "sequence":
                expect(output).to_be_hidden()
            page.evaluate("window.oldOutput.click()")
            assert snapshot() == before
            show(version)
            if lang == "ja":
                source("補正").click()
                output.click()
            else:
                drag_to_output()
            expect(result).to_be_focused()
            page.keyboard.press("Delete")
            updated = deepcopy(original)
            updated["subgraphs"][version - 1]["output"] = "補正"
            assert page.evaluate("project") == updated
            assert page.evaluate("[scope, wire, undo.length, redo.length]") == [0, None, 1, 0]
            expect(result).to_have_attribute("data-body-id", "補正")
            expect(output).to_be_hidden()
            run(7)
            with page.expect_download() as download:
                page.click("#save")
            saved = json.loads(download.value.path().read_bytes())
            assert {d["version"]: d["output"] for d in saved["subgraphs"]} == {
                d["version"]: d["output"] for d in updated["subgraphs"]}
            page.click("#undo")
            assert page.evaluate("project") == original
            run(10 + version)
            page.click("#redo")
            assert page.evaluate("project") == updated
            run(7)

            # An arithmetic expression can become the output again.
            load(updated)
            source("sum").click()
            output.click()
            assert page.evaluate("project") == original
            run(10 + version)

            protected = deepcopy(original)
            body = protected["subgraphs"][version - 1]
            body["exports"] = ["補正"]
            body["graph"]["nodes"].append({"id": "draft", "op": "add", "inputs": ["base"]})
            load(protected)
            before = snapshot()
            for key in ("補正", "draft"):
                source(key).click()
                output.click()
                assert snapshot() == before
                output.press("Escape")
                expect(output).to_be_hidden()
                expect(source(key)).to_be_focused()

            shared = deepcopy(original)
            owner = shared["graph"]["nodes"][1]
            shared["graph"]["nodes"].append({**deepcopy(owner), "id": "other"})
            load(shared)
            before = snapshot()
            expect(card.locator(".innerOutput, .regionOutput")).to_have_count(0)
            page.evaluate("window.oldOutput.click()")
            assert snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en branch and step output click/drag, undo, save, types, IME, cleanup, stale and shared")
