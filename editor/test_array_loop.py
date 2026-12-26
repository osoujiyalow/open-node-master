"""Build a summing For loop from an array card without replacing existing consumers."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(values):
    # Reserve likely generated IDs to exercise non-destructive naming.
    return {
        "schema_version": 2,
        "graph": {"nodes": [
            {"id": "size1", "label": "試料 / Samples", "op": {"constant": values}},
            {"id": "for_loop1", "op": "display", "inputs": ["size1"]},
        ]},
        "subgraphs": [],
        "layout": {},
    }


def verify_loop(project, values, display=None):
    main = {n["id"]: n for n in project["graph"]["nodes"]}
    assert len(main) == len(project["graph"]["nodes"]) == (6 if display else 5)
    assert main["size1"]["op"] == {"constant": values}
    assert main["for_loop1"]["op"] == "display"
    assert main["for_loop1"]["inputs"] == ["size1"]
    loop, = [n for n in main.values() if isinstance(n["op"], dict) and "for_loop" in n["op"]]
    count, seed, source = loop["inputs"]
    assert source == "size1"
    assert main[count]["op"] == "size" and main[count]["inputs"] == [source]
    assert main[seed]["op"] == {"constant": 0}
    assert type(main[seed]["op"]["constant"]) in (int, float)
    if display:
        assert main[display]["op"] == "display"
        assert main[display]["inputs"] == [loop["id"]]
    body, = project["subgraphs"]
    assert loop["op"]["for_loop"]["body"] == {"id": body["id"], "version": body["version"]}
    inner = body["graph"]["nodes"]
    params = {n["op"]["param"]["index"]: n for n in inner
              if isinstance(n["op"], dict) and "param" in n["op"]}
    assert len(params) == 3
    state, index, array = [params[i] for i in range(3)]
    assert [p["op"]["param"]["ty"] for p in [state, index, array]] == ["number", "number", "array"]
    element, = [n for n in inner if n["op"] == "index"]
    update, = [n for n in inner if n["op"] == "add"]
    assert element["inputs"] == [array["id"], index["id"]]
    assert set(update["inputs"]) == {state["id"], element["id"]}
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
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def check_refusals():
        # Leave an existing undo record in place. A rejected command must
        # preserve both the graph and the exact contents of the history.
        for reason in ("number", "typed_vector", "too_long", "ime"):
            page.evaluate("doc => load(doc, '拒否試験')", fixture([2, 3, 4]))
            page.evaluate("""reason => change(() => {
                const n = node("size1");
                if (reason === "number") n.op.constant = 9;
                if (reason === "typed_vector") n.op.constant = {dtype:"u8", values:["3"]};
                if (reason === "too_long") n.op.constant = Array(100001).fill(1);
                n.label = "履歴を維持";
            })""", reason)
            if reason == "ime":
                page.dispatch_event("#search", "compositionstart")
            try:
                error = page.evaluate("""() => {
                    const snapshot = () => str([project, undo, redo, dirty, [...selected]]);
                    const previous = snapshot();
                    try {
                        addArraySumLoop("size1");
                        return null;
                    } catch (err) {
                        if (err.constructor !== Error || snapshot() !== previous) throw err;
                        return err.message;
                    }
                }""")
                assert error, reason
                if reason == "too_long":
                    assert "100000" in error
            finally:
                if reason == "ime":
                    page.dispatch_event("#search", "compositionend")
            page.click("#undo")
            assert page.evaluate("project") == fixture([2, 3, 4])

    def check_dangling_ids():
        before = fixture([2, 3, 4])
        before["graph"]["nodes"].extend([
            {"id": "draft", "op": "add", "inputs": ["size2", "zero1"], "after": ["for_loop2"]},
            {"id": "missing", "op": {"call": {"id": "arraySum1", "version": 1}}},
        ])
        page.evaluate("doc => load(doc, '未解決の配線')", before)
        loop_id = page.evaluate("addArraySumLoop('size1')")
        result = page.evaluate("project")
        main = {n["id"]: n for n in result["graph"]["nodes"]}
        assert main.keys().isdisjoint({"size2", "zero1", "for_loop2"})
        assert main["draft"] == before["graph"]["nodes"][2]
        assert main["missing"] == before["graph"]["nodes"][3]
        body, = result["subgraphs"]
        assert body["id"] != "arraySum1"
        assert main[loop_id]["op"]["for_loop"]["body"]["id"] == body["id"]
        page.click("#undo")
        assert page.evaluate("project") == before

    captions = set()
    # A full copy per iteration would use over 64 MiB for these elements.
    samples = list(range(1, 3001))
    page.evaluate("doc => load(doc, '固定配列')", fixture(samples))
    page.evaluate("""() => {
        const loopId = addArraySumLoop("size1");
        connect(node("for_loop1"), 0, loopId);
    }""")
    run({"for_loop1": 4501500})

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        check_refusals()
        check_dangling_ids()
        for values, total in [([], 0), ([2, 3, 4], 9)]:
            before = fixture(values)
            page.evaluate("doc => load(doc, '配列の積算')", before)
            original = {"for_loop1": values}
            run(original)
            page.click('#nodes [data-id="size1"]', button="right")
            action = page.locator('#menu [data-action="array-loop"]')
            captions.add(action.inner_text())
            action.click()
            wrapped = page.evaluate("project")
            loop_id = verify_loop(wrapped, values)
            assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
            run(original)

            page.click("#undo")
            assert page.evaluate("project") == before
            run(original)
            page.click("#redo")
            assert page.evaluate("project") == wrapped
            run(original)

            # The user explicitly attaches the result display to the new output.
            page.click(f'#nodes [data-id="{loop_id}"] .pin.out', button="right")
            page.click('#menu [data-action="display"]')
            result = page.evaluate("project")
            display, = [n["id"] for n in result["graph"]["nodes"]
                        if n["op"] == "display" and n["id"] != "for_loop1"]
            assert verify_loop(result, values, display) == loop_id
            expected = {**original, display: total}
            run(expected)
            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            assert verify_loop(json.loads(data), values, display) == loop_id
            name = f"積算-{language}-{len(values)}"
            page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                           "buffer": data})
            page.wait_for_function("expected => !job && name === expected", arg=name)
            assert verify_loop(page.evaluate("project"), values, display) == loop_id
            run(expected)

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en array For, empty and populated sums, existing wire, undo/redo and reload")
