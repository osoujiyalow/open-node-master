"""Build a bounded array sum through the offline editor's context menu."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(values):
    return {
        "schema_version": 2,
        "graph": {"nodes": [
            {"id": "samples", "label": "試料 / Samples", "op": {"constant": values}},
            {"id": "original", "op": "display", "inputs": ["samples"]},
        ]},
        "subgraphs": [],
        "layout": {},
    }


def verify(project, values, maximum, initial=0):
    nodes = {n["id"]: n for n in project["graph"]["nodes"]}
    assert nodes["samples"]["op"] == {"constant": values}
    assert nodes["original"]["inputs"] == ["samples"]
    loop, = [n for n in nodes.values() if isinstance(n["op"], dict) and "for_loop" in n["op"]]
    count, seed, source = loop["inputs"]
    assert source == "samples" and nodes[count]["op"] == "clamp"
    size, lower, upper = nodes[count]["inputs"]
    assert nodes[size]["op"] == "size" and nodes[size]["inputs"] == [source]
    assert len({seed, lower, upper}) == 3
    for key, expected in [(lower, 0), (upper, maximum), (seed, initial)]:
        assert nodes[key]["op"] == {"constant": expected}
        assert type(nodes[key]["op"]["constant"]) in (int, float)
    return loop["id"], seed


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def run(expected):
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    captions = set()

    def open_dialog():
        page.click('#nodes [data-id="samples"]', button="right")
        assert page.locator('#menu [data-action="array-loop"]').is_visible()
        action = page.locator('#menu [data-action="array-loop-limit"]')
        captions.add(action.inner_text())
        action.click()
        page.wait_for_selector("#arrayLimitDialog")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def check_refusals():
        before = snapshot()
        open_dialog()
        for invalid in ("-1", "1.5", "", "100001"):
            page.fill("#arrayLimitValue", invalid)
            page.click("#arrayLimitApply")
            assert page.is_visible("#arrayLimitDialog")
            assert page.inner_text("#arrayLimitError").strip(), invalid
            assert snapshot() == before
        page.fill("#arrayLimitValue", "2")
        page.click("#arrayLimitCancel")
        page.wait_for_selector("#arrayLimitDialog", state="hidden")
        assert snapshot() == before

        # A valid number under IME composition cannot commit the template.
        open_dialog()
        page.fill("#arrayLimitValue", "2")
        page.dispatch_event("#arrayLimitValue", "compositionstart")
        page.keyboard.press("Enter")
        page.click("#arrayLimitApply")
        assert page.is_visible("#arrayLimitDialog")
        assert snapshot() == before
        page.dispatch_event("#arrayLimitValue", "compositionend")
        assert page.input_value("#arrayLimitValue") == "2"
        assert not page.inner_text("#arrayLimitError").strip()

        # Simulate a changed selection without replacing the source card.
        page.evaluate("() => { selected = new Set(['original']); }")
        page.click("#arrayLimitApply")
        assert page.is_visible("#arrayLimitDialog")
        assert page.inner_text("#arrayLimitError").strip()
        assert page.evaluate("[...selected]") == ["original"]
        assert snapshot() == before
        page.click("#arrayLimitCancel")
        page.wait_for_selector("#arrayLimitDialog", state="hidden")

        # Numeric checks must also apply to callers outside the dialog.
        for bad in [-1, 0.5, 100001, "2", None]:
            assert page.evaluate("""maximum => {
                try {
                    addArraySumLoop("samples", maximum);
                    return false;
                } catch (error) {
                    return error.constructor === Error && !!error.message;
                }
            }""", bad)
            assert snapshot() == before

    def check_large_array():
        # A 100001-element source exceeds the unbounded loop's trip limit.
        # Only the first two elements should reach the accumulator.
        page.evaluate("""doc => {
            doc.graph.nodes = [doc.graph.nodes[0]];
            doc.graph.nodes[0].op.constant = [2, 3, ...Array(99999).fill(7)];
            load(doc, "大配列");
        }""", fixture([]))
        open_dialog()
        page.fill("#arrayLimitValue", "2")
        page.click("#arrayLimitApply")
        page.wait_for_selector("#arrayLimitDialog", state="hidden")
        assert page.evaluate("node('samples').op.constant.length") == 100001
        loop = page.evaluate("nodes().find(n => n.op.for_loop).id")
        page.click(f'#nodes [data-id="{loop}"] .pin.out', button="right")
        page.click('#menu [data-action="display"]')
        display = page.evaluate("nodes().find(n => n.op === 'display').id")
        run({display: 5})

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        check_large_array()
        for values, maximum, total in [
            ([2, 3, 4], 0, 0),
            ([2, 3, 4], 2, 5),
            ([2, 3, 4], 100000, 9),
            ([], 2, 0),
        ]:
            before = fixture(values)
            page.evaluate("doc => load(doc, '回数上限')", before)
            if maximum == 0:
                check_refusals()
            open_dialog()
            page.fill("#arrayLimitValue", str(maximum))
            page.click("#arrayLimitApply")
            page.wait_for_selector("#arrayLimitDialog", state="hidden")
            wrapped = page.evaluate("project")
            loop, seed = verify(wrapped, values, maximum)
            assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
            page.click("#undo")
            assert page.evaluate("project") == before
            page.click("#redo")
            assert page.evaluate("project") == wrapped

            page.click(f'#nodes [data-id="{loop}"] .pin.out', button="right")
            page.click('#menu [data-action="display"]')
            display, = page.evaluate("nodes().filter(n => n.op === 'display' && n.id !== 'original').map(n => n.id)")
            expected = {"original": values, display: total}
            run(expected)
            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            assert verify(json.loads(data), values, maximum) == (loop, seed)
            name = f"上限-{language}-{maximum}-{len(values)}"
            page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                           "buffer": data})
            page.wait_for_function("expected => !job && name === expected", arg=name)
            assert verify(page.evaluate("project"), values, maximum) == (loop, seed)
            run(expected)

            # A positive seed larger than the count must leave the lower bound
            # at zero even when no samples are read.
            page.click(f'#nodes [data-id="{seed}"]')
            page.fill("#constantValue", "11")
            page.click("#panel .primary")
            verify(page.evaluate("project"), values, maximum, initial=11)
            run({"original": values, display: 11 + total})
            page.click("#undo")
            run(expected)

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en bounded sums, invalid limits, cancel, independent seed, undo and reload")
