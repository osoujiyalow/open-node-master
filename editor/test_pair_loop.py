"""Build a dot product from two selected number arrays in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(weights):
    return {
        "schema_version": 2,
        "graph": {"nodes": [
            {"id": "a", "label": "測定値 / Samples", "op": {"constant": [2, 3, 4]}},
            {"id": "b", "label": "重み / Weights", "op": {"constant": weights}},
            {"id": "readings", "op": "display", "inputs": ["a"]},
            {"id": "weights", "op": "display", "inputs": ["b"]},
        ]},
        "subgraphs": [],
        "layout": {},
    }


def verify(doc, weights, shortest, display=None):
    main = {n["id"]: n for n in doc["graph"]["nodes"]}
    assert len(main) == len(doc["graph"]["nodes"]) == (8 if display else 7)
    for n in fixture(weights)["graph"]["nodes"]:
        assert main[n["id"]]["op"] == n["op"]
        assert main[n["id"]].get("inputs", []) == n.get("inputs", [])

    loop, = [n for n in main.values() if isinstance(n["op"], dict) and "for_loop" in n["op"]]
    count, initial, left, right = loop["inputs"]
    assert {left, right} == {"a", "b"}
    assert main[count]["op"]["array_trip_count"].get("shortest", False) is shortest
    assert main[count]["inputs"] == [left, right]
    assert main[initial]["op"] == {"constant": 0}
    if display:
        assert main[display]["op"] == "display"
        assert main[display]["inputs"] == [loop["id"]]

    body, = doc["subgraphs"]
    assert loop["op"]["for_loop"]["body"] == {"id": body["id"], "version": body["version"]}
    inner = body["graph"]["nodes"]
    params = {n["op"]["param"]["index"]: n for n in inner
              if isinstance(n["op"], dict) and "param" in n["op"]}
    assert sorted(params) == [0, 1, 2, 3]
    state, index, a, b = [params[i] for i in range(4)]
    assert [p["op"]["param"]["ty"] for p in [state, index, a, b]] == ["number", "number", "array", "array"]
    elements = [n for n in inner if n["op"] == "index"]
    assert len(elements) == 2
    assert {tuple(n["inputs"]) for n in elements} == {(a["id"], index["id"]), (b["id"], index["id"])}
    product, = [n for n in inner if n["op"] == "multiply"]
    assert set(product["inputs"]) == {n["id"] for n in elements}
    update, = [n for n in inner if n["op"] == "add"]
    assert set(update["inputs"]) == {state["id"], product["id"]}
    assert body["output"] == update["id"]
    return loop["id"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        if expected is None:
            assert page.locator("#report.error").count(), page.inner_text("#report")
            assert "ARRAY_LENGTH_MISMATCH" in page.inner_text("#report")
            assert page.evaluate("result?.outputs") is None
        else:
            assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def select_pair(shortest):
        first, second = ("b", "a") if shortest else ("a", "b")
        page.click(f'#nodes [data-id="{first}"]')
        page.click(f'#nodes [data-id="{second}"]', modifiers=["Shift"])
        page.click(f'#nodes [data-id="{first}"]', button="right")
        assert page.evaluate("[...selected].sort()") == ["a", "b"]
        strict = page.locator('#menu [data-action="pair-loop"]')
        limited = page.locator('#menu [data-action="pair-loop-shortest"]')
        labels = (strict.inner_text(), limited.inner_text())
        assert labels[0] != labels[1]
        (limited if shortest else strict).click()
        return labels

    def check_refusals():
        page.evaluate("doc => load(doc, '積和の検証')", fixture([10, 20, 30]))
        for case in ("duplicate", "missing", "type", "policy", "long", "both_long", "ime"):
            if case == "ime":
                page.dispatch_event("#search", "compositionstart")
            try:
                assert page.evaluate("""reason => {
                    const a = node("a"), b = node("b");
                    const oldA = a.op.constant, oldB = b.op.constant;
                    const ids = ["a", "b"];
                    if (reason === "duplicate") ids[1] = "a";
                    if (reason === "missing") ids.pop();
                    if (reason === "type") b.op.constant = 3;
                    if (reason === "long" || reason === "both_long")
                        a.op.constant = Array(100001).fill(1);
                    if (reason === "both_long") b.op.constant = a.op.constant;
                    const policy = reason === "policy" ? "false" : reason === "both_long";
                    const snapshot = () => str([project, undo, redo, dirty]);
                    const before = snapshot();
                    try {
                        addPairLoop(ids, policy);
                        return false;
                    } catch (error) {
                        return error.constructor === Error && !!error.message && snapshot() === before;
                    } finally {
                        a.op.constant = oldA;
                        b.op.constant = oldB;
                    }
                }""", case), case
            finally:
                if case == "ime":
                    page.dispatch_event("#search", "compositionend")

    captions = set()
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        check_refusals()
        for weights, shortest, total in [
            ([10, 20, 30], False, 200),
            ([10, 20], False, None),
            ([10, 20], True, 80),
            ([], True, 0),
        ]:
            original = fixture(weights)
            page.evaluate("doc => load(doc, '積和')", original)
            existing = {"readings": [2, 3, 4], "weights": weights}
            run(existing)
            captions.add(select_pair(shortest))
            wrapped = page.evaluate("project")
            loop_id = verify(wrapped, weights, shortest)
            assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
            page.click("#undo")
            assert page.evaluate("project") == original
            run(existing)
            page.click("#redo")
            assert page.evaluate("project") == wrapped

            page.click(f'#nodes [data-id="{loop_id}"] .pin.out', button="right")
            page.click('#menu [data-action="display"]')
            attached = page.evaluate("project")
            display, = [n["id"] for n in attached["graph"]["nodes"]
                        if n["op"] == "display" and n["id"] not in existing]
            assert verify(attached, weights, shortest, display) == loop_id
            if total is None:
                run(None)
                assert page.evaluate("project") == attached
                continue

            expected = {**existing, display: total}
            run(expected)
            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            assert verify(json.loads(data), weights, shortest, display) == loop_id
            name = f"積和-{language}-{shortest}-{len(weights)}"
            page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                           "buffer": data})
            page.wait_for_function("expected => !job && name === expected", arg=name)
            assert verify(page.evaluate("project"), weights, shortest, display) == loop_id
            run(expected)

            # Equal lengths at creation time must not remove the runtime guard.
            if not shortest:
                page.click('#nodes [data-id="b"]')
                page.fill("#constantValue", "[10,20]")
                page.click("#panel .primary")
                run(None)
                page.click("#undo")
                run(expected)

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en paired arrays, strict and shortest, existing displays, undo/redo and reload")
