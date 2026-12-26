"""Verify state and element labels in expanded For and While loops offline."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(kind, indexed):
    # The iteration parameter is called "turn". The node named "i" is fixed.
    # Only the second of three array arguments can supply a current element.
    config = {"body": {"id": "step", "version": 1}}
    inputs = ["seed", "reference", "samples", "whole"]
    if kind == "while_loop":
        config["max_iterations"] = 4
    else:
        inputs.insert(0, "count")
    return {
        "schema_version": 2, "layout": {},
        "graph": {"nodes": [
            {"id": "count", "op": {"constant": 3}},
            {"id": "seed", "op": {"constant": 1}},
            {"id": "reference", "op": {"constant": [2, 9, 8]}},
            {"id": "samples", "op": {"constant": [3, 4, 5]}},
            {"id": "whole", "op": {"constant": [1, 2]}},
            {"id": "loop", "op": {kind: config}, "inputs": inputs},
            {"id": "final", "op": "display", "inputs": ["loop"]},
        ]},
        "subgraphs": [{
            "id": "step", "version": 1, "output": "next",
            **({"stop": "done"} if kind == "while_loop" else {}),
            "graph": {"nodes": [
                {"id": "state", "op": {"param": {"index": 0, "ty": "number"}}},
                {"id": "turn", "op": {"param": {"index": 1, "ty": "number"}}},
                {"id": "ref", "op": {"param": {"index": 2, "ty": "array"}}},
                {"id": "値", "op": {"param": {"index": 3, "ty": "array"}}},
                {"id": "all", "op": {"param": {"index": 4, "ty": "array"}}},
                {"id": "i", "op": {"constant": 0}},
                {"id": "one", "op": {"constant": 1}},
                {"id": "fixed", "op": "index", "inputs": ["ref", "i"]},
                {"id": "read", "op": "index", "inputs": ["値", "turn" if indexed else "i"]},
                {"id": "length", "op": "size", "inputs": ["all"]},
                {"id": "offset", "op": "add", "inputs": ["length", "fixed"]},
                {"id": "sample", "op": "add", "inputs": ["read", "offset"]},
                {"id": "next", "op": "add", "inputs": ["state", "sample"]},
                {"id": "done", "op": "greater", "inputs": ["turn", "one"]},
            ]},
        }],
    }


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes [data-id="loop"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"final": expected}, page.inner_text("#report")

    def check_labels(kind, indexed, english):
        initial = card.locator(".loopPinLabel.loopInitial")
        final = card.locator(".loopPinLabel.loopFinal")
        for label, captions in [
            (initial, ("Initial", "▶ Previous") if english else ("初期値", "▶ 前回値")),
            (final, ("Final", "Next ▶") if english else ("最終値", "次回値 ▶")),
        ]:
            assert label.is_visible()
            text = " ".join(label.inner_text().split())
            assert all(caption in text for caption in captions), text
        assert initial.bounding_box()["x"] < final.bounding_box()["x"]
        assert card.locator(".loopBodyNode.loopPrevious").get_attribute("data-body-id") == "state"
        assert card.locator(".loopBodyNode.loopNext").get_attribute("data-body-id") == "next"
        labels = card.locator(".loopPinLabel.indexed")
        arrays = card.locator(".loopBodyNode.loopIndexed")
        elements = card.locator(".loopBodyNode.loopElement")
        assert labels.count() == arrays.count() == elements.count() == int(indexed)
        assert sum("[i]" in text for text in card.locator(".loopPinLabel").all_inner_texts()) == int(indexed)
        if indexed:
            assert labels.is_visible() and "[i]" in labels.inner_text()
            assert arrays.get_attribute("data-body-id") == "値"
            assert elements.get_attribute("data-body-id") == "read"
            assert ("Current element" if english else "今回の要素") in elements.inner_text()
            # A While has no count input, so this array occupies a different pin.
            index = 3 if kind == "for_loop" else 2
            pin = card.locator(f'.pin[data-index="{index}"]')
            assert labels.evaluate("""(label, pin) => {
                const a = label.getBoundingClientRect(), b = pin.getBoundingClientRect();
                return Math.abs(a.top + a.height / 2 - b.top - b.height / 2) < 3;
            }""", pin.element_handle())

    for kind in ("for_loop", "while_loop"):
        for indexed in (True, False):
            page.evaluate("doc => load(doc, '受渡し / Transfers')", fixture(kind, indexed))
            expected = 25 if indexed else 22
            run(expected)
            saved = save()
            before = snapshot()
            card.locator(".loopExpand").click()
            for lang in ("ja", "en"):
                if page.locator("html").get_attribute("lang") != lang:
                    page.click("#lang")
                check_labels(kind, indexed, lang == "en")
                assert snapshot() == before
            run(expected)
            assert save() == saved
            card.locator(".loopExpand").click()
            assert not card.locator(".loopPinLabel,.loopIndexed,.loopElement").count()
            assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: bilingual For/While state labels, iteration indexing, fixed/whole arrays, save and execution")
