"""Wire an array to an existing For and consume its indexed values in the frame."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def nodes(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


def fixture(values, count):
    return {
        "schema_version": 2,
        "graph": {"nodes": [
            {"id": "count", "op": {"constant": count}},
            {"id": "seed", "op": {"constant": 10}},
            {"id": "samples", "op": {"constant": values}},
            {"id": "loop", "op": {"for_loop": {"body": {"id": "step", "version": 1}}},
             "inputs": ["count", "seed"]},
            {"id": "final", "op": "display", "inputs": ["loop"]},
            {"id": "values", "op": "history", "inputs": ["loop"]},
            {"id": "history", "op": "display", "inputs": ["values"]},
        ]},
        "subgraphs": [{"id": "step", "version": 1, "output": "next", "graph": {"nodes": [
            {"id": "state", "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
            {"id": "one", "op": {"constant": 1}},
            {"id": "next", "op": "add", "inputs": ["state", "one"]},
        ]}}],
        "layout": {"onm3": {"main": {
            "count": {"x": 20, "y": 40}, "seed": {"x": 20, "y": 170},
            "samples": {"x": 20, "y": 300}, "loop": {"x": 290, "y": 100},
            "final": {"x": 800, "y": 80}, "values": {"x": 800, "y": 220},
            "history": {"x": 1020, "y": 220},
        }}},
    }


def verify_added(before, after):
    main = nodes(after)
    bounded, seed, source = main["loop"]["inputs"]
    assert (seed, source) == ("seed", "samples")
    assert main["loop"]["op"] == nodes(before)["loop"]["op"]
    assert main[bounded]["op"] == "clamp"
    size, zero, limit = main[bounded]["inputs"]
    assert main[size]["op"] == "size" and main[size]["inputs"] == [source]
    assert main[zero]["op"] == {"constant": 0}
    assert limit == "count" and main[limit]["op"] == nodes(before)["count"]["op"]
    body, = after["subgraphs"]
    inner = nodes(body)
    element, = [n for n in inner.values() if n["op"] == "index"]
    param, i = element["inputs"]
    assert i == "i"
    assert inner[param]["op"]["param"] == {"index": 2, "ty": "array"}
    assert body["output"] == "next" and inner["next"]["inputs"] == ["state", "one"]
    return element["id"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    loop = page.locator('#nodes [data-id="loop"]')
    inlet = loop.locator(".loopIndexInlet")
    pin = page.locator('#nodes [data-id="samples"] .pin.out')

    def expand():
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()

    def load(doc):
        page.evaluate("doc => load(doc, '配列の反復')", doc)
        expand()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def run(history):
        page.click("#run")
        page.wait_for_function("!job")
        expected = {"history": history, "final": history[-1] if history else 10}
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def reject(doc):
        load(doc)
        before = snapshot()
        pin.click()
        if inlet.is_visible() and inlet.is_enabled():
            inlet.click()
        assert snapshot() == before
        page.keyboard.press("Escape")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        values = [3, -2, 7.5]
        original = fixture(values, 5)
        load(original)
        expect(inlet).not_to_be_visible()
        before = snapshot()
        pin.click()
        expect(inlet).to_be_visible()
        labels.add((inlet.inner_text(), inlet.get_attribute("title")))
        page.dispatch_event("#search", "compositionstart")
        inlet.click()
        page.dispatch_event("#search", "compositionend")
        assert snapshot() == before
        if not page.evaluate("wire"):
            pin.click()
        inlet.click()
        assert page.evaluate("[wire, undo.length, redo.length, scope]") == [None, 1, 0, 0]
        added = page.evaluate("project")
        index = verify_added(original, added)
        run([11, 12, 13])
        page.click("#undo")
        assert page.evaluate("project") == original
        run([11, 12, 13, 14, 15])
        page.click("#redo")
        assert page.evaluate("project") == added
        expand()
        loop.locator('.loopBodyNode[data-body-id="next"]').click(button="right")
        page.click('#innerWireDialog [data-index="1"]')
        disconnected = page.evaluate("project")
        loop.locator(f'.innerOutput[data-body-id="{index}"]').click()
        loop.locator('.innerInput[data-body-id="next"][data-index="1"]').click()
        wired = page.evaluate("project")
        assert nodes(wired["subgraphs"][0])["next"]["inputs"] == ["state", index]
        run([13, 11, 18.5])
        page.click("#undo")
        assert page.evaluate("project") == disconnected
        page.click("#redo")
        assert page.evaluate("project") == wired

        # Change sources after wiring: length and the old N are live dependencies.
        for data, limit, history in [([], 5, []), (values, 2, [13, 11]), (values, 0, []),
                                     ([0.25], 5, [10.25])]:
            doc = deepcopy(wired)
            nodes(doc)["count"]["op"]["constant"] = limit
            nodes(doc)["samples"]["op"]["constant"] = data
            page.evaluate("doc => load(doc, '再実行')", doc)
            run(history)

        reject(fixture(3, 5))
        reject(fixture(values, 1.5))
        reject(fixture(values, -1))
        shared = fixture(values, 5)
        shared["graph"]["nodes"].append({**nodes(shared)["loop"], "id": "another"})
        shared["layout"]["onm3"]["main"]["another"] = {"x": 820, "y": 450}
        reject(shared)
        ordered = fixture(values, 5)
        nodes(ordered)["samples"]["after"] = ["loop"]
        reject(ordered)
        second = deepcopy(added)
        nodes(second)["loop"]["inputs"][0] = "count"
        second["graph"]["nodes"].append({"id": "other", "op": {"constant": [1, 2]}})
        nodes(second)["loop"]["inputs"][2] = "other"
        second["layout"]["onm3"]["main"]["other"] = {"x": 820, "y": 450}
        reject(second)

    large = fixture(values, 5)
    large["subgraphs"][0]["graph"]["nodes"].extend(
        {"id": f"extra{i}", "op": {"constant": i}} for i in range(30))
    load(large)
    pin.click()
    inlet.click()
    expect(loop.locator('.loopBodyNode[data-body-id="element1"]')).to_be_in_viewport()
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en indexed For inlet, live N/array bounds, in-frame sum, undo/redo and guards")
