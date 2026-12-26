"""CTL-008: use two indexed arrays in an existing For, with an explicit length policy."""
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
            {"id": "weights", "op": {"constant": [4, -1.5]}},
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
            "weights": {"x": 20, "y": 440},
            "final": {"x": 800, "y": 80}, "values": {"x": 800, "y": 220},
            "history": {"x": 1020, "y": 220},
        }}},
    }


def verify_second(first, second, shortest):
    main = nodes(second)
    old_count = nodes(first)["loop"]["inputs"][0]
    assert main[old_count] == nodes(first)[old_count]
    bounded, seed, a, b = main["loop"]["inputs"]
    assert (seed, a, b) == ("seed", "samples", "weights")
    assert main[bounded]["op"] == "clamp"
    length, zero, limit = main[bounded]["inputs"]
    assert main[zero]["op"] == {"constant": 0} and limit == "count"
    assert main[length]["op"]["array_trip_count"].get("shortest", False) is shortest
    assert main[length]["inputs"] == [a, b]
    body = nodes(second["subgraphs"][0])
    original = nodes(first["subgraphs"][0])
    assert all(body[k] == original[k] for k in original)
    new = [body[k] for k in body.keys() - original.keys()]
    element, = [n for n in new if n["op"] == "index"]
    param, i = element["inputs"]
    assert i == "i"
    assert body[param]["op"]["param"] == {"index": 3, "ty": "array"}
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
    dialog = page.locator("#secondInletDialog")
    shortest = dialog.locator("#secondShortest")
    apply = dialog.locator("#secondApply")

    def expand():
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()

    def connect(source):
        expand()
        if page.evaluate("wire") != source:
            page.click(f'#nodes [data-id="{source}"] .pin.out')
        inlet.click()
        if source == "weights":
            expect(dialog).to_be_visible()
            expect(shortest).not_to_be_checked()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def run(history):
        page.click("#run")
        page.wait_for_function("!job")
        report = page.inner_text("#report")
        if history is None:
            assert "ARRAY_LENGTH_MISMATCH" in report, report
            return
        expected = {"history": history, "final": history[-1] if history else 10}
        assert page.evaluate("result?.outputs") == expected, report

    captions = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        doc = fixture([100, 200, 300], 5)
        if lang == "en":
            nodes(doc)["count"]["after"] = ["seed"]
        page.evaluate("doc => load(doc, 'ふたつの配列')", doc)
        connect("samples")
        first = page.evaluate("project")
        assert page.evaluate("undo.length") == 1
        before = snapshot()
        connect("weights")
        captions.add(dialog.inner_text())
        shortest.check()
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        assert snapshot() == before

        connect("weights")
        apply.click()
        expect(dialog).not_to_be_visible()
        strict = page.evaluate("project")
        verify_second(first, strict, False)
        assert page.evaluate("[wire, undo.length, scope]") == [None, 2, 0]
        run(None)
        page.click("#undo")
        assert page.evaluate("project") == first
        run([11, 12, 13])

        connect("weights")
        shortest.check()
        apply.click()
        expect(dialog).not_to_be_visible()
        second = page.evaluate("project")
        index = verify_second(first, second, True)
        assert page.evaluate("[wire, undo.length, redo.length]") == [None, 2, 0]
        run([11, 12])
        page.click("#undo")
        assert page.evaluate("project") == first
        page.click("#redo")
        assert page.evaluate("project") == second

        expand()
        loop.locator('.loopBodyNode[data-body-id="next"]').click(button="right")
        page.click('#innerWireDialog [data-index="1"]')
        loop.locator(f'.innerOutput[data-body-id="{index}"]').click()
        loop.locator('.innerInput[data-body-id="next"][data-index="1"]').click()
        wired = page.evaluate("project")
        assert nodes(wired["subgraphs"][0])["next"]["inputs"] == ["state", index]
        run([14, 12.5])
        for a, b, n, history in [
            ([1, 2, 3], [4, 5], 1, [14]),
            ([1], [4, 5], 3, [14]),
            ([1, 2], [4, 5], 2, [14, 19]),
            ([], [4, 5], 3, []),
            ([1, 2], [], 3, []),
            ([1, 2], [4, 5], 0, []),
        ]:
            doc = deepcopy(wired)
            main = nodes(doc)
            for name, value in [("count", n), ("samples", a), ("weights", b)]:
                main[name]["op"]["constant"] = value
            page.evaluate("doc => load(doc, '上限と空配列')", doc)
            run(history)

    assert len(captions) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en second For inlet, strict/shortest, cancel, undo/redo, live caps and sum")
