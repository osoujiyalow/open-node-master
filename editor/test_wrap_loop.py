"""Turn a selected increment into a For or While in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(kind, count):
    nodes = [
        {"id": "initial", "op": {"constant": 2}},
        {"id": "one", "op": {"constant": 1}},
        {"id": "next", "label": "次の値 / Next", "op": "add", "inputs": ["initial", "one"]},
        {"id": "out", "op": "display", "inputs": ["next"]},
    ]
    if kind == "for":
        nodes.append({"id": "count", "op": {"constant": count}})
    else:
        nodes.extend([
            {"id": "limit", "op": {"constant": 4}},
            {"id": "done", "op": "greater", "inputs": ["next", "limit"]},
        ])
    doc = {"schema_version": 2, "graph": {"nodes": nodes}, "subgraphs": [], "layout": {}}
    return json.dumps(doc, ensure_ascii=False).encode("utf-8")


def verify_wiring(doc, kind):
    main = {n["id"]: n for n in doc["graph"]["nodes"]}
    body, = doc["subgraphs"]
    loop = main["next"]
    config = loop["op"][kind + "_loop"]
    assert config["body"] == {"id": body["id"], "version": body["version"]}
    assert main["out"]["inputs"] == ["next"]
    assert body["output"] == "next"
    inner = {n["id"]: n for n in body["graph"]["nodes"]}
    assert inner["next"]["op"] == "add"
    assert inner["next"]["label"] == "次の値 / Next"
    params = {n["op"]["param"]["index"]: n["id"] for n in inner.values()
              if isinstance(n["op"], dict) and "param" in n["op"]}
    assert 1 in params
    offset = 0 if kind == "for" else 1
    one = params[loop["inputs"].index("one") + offset]
    assert inner["next"]["inputs"] == [params[0], one]
    if kind == "for":
        assert loop["inputs"] == ["count", "initial", "one"]
        assert not body.get("stop")
    else:
        assert loop["inputs"][0] == "initial"
        assert set(loop["inputs"][1:]) == {"one", "limit"}
        assert body["stop"] == "done" and "done" not in main
        assert config["max_iterations"] == 3
        assert inner["done"]["op"] == "greater"
        limit = params[loop["inputs"].index("limit") + offset]
        assert inner["done"]["inputs"] == ["next", limit]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def load(name, data):
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def run(expected):
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    def open_dialog(kind):
        first = page.locator('#nodes [data-id="next"]')
        first.click()
        if kind == "while":
            page.click('#nodes [data-id="done"]', modifiers=["Shift"])
        first.click(button="right")
        page.click(f'#menu [data-action="wrap-{kind}"]')
        page.wait_for_selector("#loopWrapDialog")
        page.select_option("#loopWrapState", value="initial")
        if kind == "for":
            page.select_option("#loopWrapCount", value="count")
        else:
            page.select_option("#loopWrapStop", value="done")

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        for kind, count, expected in [("for", 0, 2), ("for", 3, 5), ("while", None, 5)]:
            name = f"反復-{language}-{kind}-{count}"
            raw = {"dtype": "f64", "value": "3"} if count == 3 and language == "en" else count
            load(name, fixture(kind, raw))
            run(3)
            before = page.evaluate("project")
            open_dialog(kind)
            if count == 0:
                page.click("#loopWrapCancel")
                page.wait_for_selector("#loopWrapDialog", state="hidden")
                assert page.evaluate("project") == before
                assert page.evaluate("[undo.length, dirty]") == [0, False]
                open_dialog(kind)
            if kind == "while":
                # The loop must stop as soon as the updated value is greater than 4.
                page.fill("#loopWrapLimit", "0")
                page.click("#loopWrapApply")
                page.wait_for_selector("#loopWrapError")
                assert page.inner_text("#loopWrapError").strip()
                assert page.evaluate("project") == before
                assert page.evaluate("[undo.length, dirty]") == [0, False]
                page.fill("#loopWrapLimit", "3")

            page.click("#loopWrapApply")
            page.wait_for_selector("#loopWrapDialog", state="hidden")
            assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
            wrapped = page.evaluate("project")
            verify_wiring(wrapped, kind)
            run(expected)

            page.click("#undo")
            assert page.evaluate("project") == before
            run(3)
            page.click("#redo")
            assert page.evaluate("project") == wrapped
            run(expected)

            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            verify_wiring(json.loads(data), kind)
            load(name + "-再読込", data)
            verify_wiring(page.evaluate("project"), kind)
            run(expected)

    # The parent starts exactly at the limit. Replacing a two-input add
    # with a three-input loop must fail before changing layout or history.
    load("境界", fixture("for", 3))
    assert page.evaluate("""() => {
        selected = new Set(["next"]);
        const original = node("out").after;
        node("out").after = Array(4093).fill("initial");
        const before = str(project);
        try {
            wrapLoopSelection("for_loop", {state:"initial",count:"count"});
            return false;
        } catch (err) {
            return err.message.includes("4096") && str(project) === before && !undo.length;
        } finally {
            node("out").after = original;
        }
    }""")
    assert not errors, errors
    browser.close()
    print("OK: ja/en wrap For 0 and 3, While stop, cancel, invalid limit, undo/redo, save/reload")
