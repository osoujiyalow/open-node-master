"""Extend the 11HV sequence in the expanded parent view, offline in both languages."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML
example = DEFAULT_HTML.parents[1] / "docs/audit/phase11hv/done.onm"
original = json.loads(example.read_text(encoding="utf-8"))


def sequence(doc):
    return next(n["op"]["sequence"] for n in doc["graph"]["nodes"] if n["id"] == "next")


def param_type(doc, ref):
    body, = [d for d in doc["subgraphs"] if (d["id"], d["version"]) == (ref["id"], ref["version"])]
    arg, = [n["op"]["param"] for n in body["graph"]["nodes"]
            if isinstance(n["op"], dict) and "param" in n["op"]]
    assert arg["index"] == 0
    return arg["ty"]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="next"]')
    tiles = card.locator(".sequenceStep[data-step]")
    append = card.locator(".sequenceAppend")
    cleanup = card.locator(".sequenceCleanupAdd")

    def expand():
        toggle = card.locator(".sequenceExpand")
        if toggle.get_attribute("aria-expanded") != "true":
            toggle.click()
        expect(append).to_be_visible()

    def check_row(*keys):
        expect(tiles).to_have_count(len(keys))
        assert tiles.evaluate_all("buttons => buttons.map(b => b.dataset.step)") == list(keys)
        assert page.evaluate("scope === 0 && !frameTrail().length && expandedLoop === node('next')")
        expect(card.locator(".sequenceDetail")).to_be_hidden()
        expect(tiles.first.locator(".sequenceHeading")).to_have_text("手順 1" if lang == "ja" else "Step 1")

    def snapshot():
        return page.evaluate("str([project, scope, frameTrail(), undo, redo, dirty])")

    def run(value):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": value}, page.inner_text("#report")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '手順追加 / Append step')", original)
        expand()
        check_row("0")
        run(3)
        before = snapshot()
        page.dispatch_event("#search", "compositionstart")
        append.click()
        cleanup.click()
        page.dispatch_event("#search", "compositionend")
        assert snapshot() == before

        append.click()
        check_row("0", "1")
        two = page.evaluate("project")
        assert sequence(two)["steps"][:1] == sequence(original)["steps"]
        assert not sequence(two).get("cleanup")
        assert param_type(two, sequence(two)["steps"][1]) == "number"
        cleanup.evaluate("b => window.oldCleanupAdd = b")
        cleanup.click()
        check_row("0", "1", "cleanup")
        with_cleanup = page.evaluate("project")
        assert sequence(with_cleanup)["steps"] == sequence(two)["steps"]
        finalizer = sequence(with_cleanup)["cleanup"]
        assert param_type(with_cleanup, finalizer) == "number"
        assert not cleanup.is_visible() or cleanup.is_disabled()
        before = snapshot()
        page.evaluate("window.oldCleanupAdd.click()")
        assert snapshot() == before

        append.click()
        check_row("0", "1", "2", "cleanup")
        extended = page.evaluate("project")
        spec = sequence(extended)
        assert spec["steps"][:2] == sequence(two)["steps"] and spec["cleanup"] == finalizer
        refs = [*spec["steps"], finalizer]
        assert len({(r["id"], r["version"]) for r in refs}) == len(extended["subgraphs"]) == 4
        assert original["subgraphs"][0] in extended["subgraphs"]
        assert page.evaluate("[undo.length, redo.length, dirty]") == [3, 0, True]
        run(3)
        for action, states in (("undo", (with_cleanup, two, original)), ("redo", (two, with_cleanup, extended))):
            for state in states:
                page.click("#" + action)
                assert page.evaluate("project") == state
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert sequence(json.loads(data)) == spec
        name = "手順と後始末-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json", "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        expand()
        check_row("0", "1", "2", "cleanup")
        assert sequence(page.evaluate("project")) == spec
        assert not cleanup.is_visible() or cleanup.is_disabled()
        run(3)

        # The next step receives the previous result. Cleanup still receives the numeric seed.
        changed = deepcopy(original)
        first = changed["subgraphs"][0]
        output = next(n for n in first["graph"]["nodes"] if n["id"] == first["output"])
        output.update(op={"constant": "測定開始"}, inputs=[])
        page.evaluate("doc => load(doc, '型変更 / Type change')", changed)
        expand()
        append.click()
        cleanup.click()
        check_row("0", "1", "cleanup")
        doc = page.evaluate("project")
        assert param_type(doc, sequence(doc)["steps"][1]) == "text"
        assert param_type(doc, sequence(doc)["cleanup"]) == "number"
        run("測定開始")

    # Pagination counts occurrences, while the document budget counts definitions.
    many = deepcopy(original)
    sequence(many)["steps"] *= 100
    page.evaluate("doc => load(doc, '100')", many)
    expand()
    append.click()
    expect(tiles).to_have_count(1)
    expect(tiles.first).to_have_attribute("data-step", "100")
    expect(tiles.first).to_be_focused()
    expect(card.locator(".sequenceNext")).to_be_disabled()
    for _ in range(4):
        append.click()
    expect(tiles.last).to_be_focused()
    assert tiles.last.evaluate("""b => {
        const v = b.closest('.inlineSequenceBody');
        return b.offsetLeft >= v.scrollLeft &&
            b.offsetLeft + b.offsetWidth <= v.scrollLeft + v.clientWidth;
    }""")
    run(102)  # 100 increments, then five pass-through steps.

    for reason in ("missing", "unwired", "budget", "unsupported"):
        draft = deepcopy(original)
        if reason == "missing":
            sequence(draft)["steps"][0]["id"] = "step2"
        elif reason == "unwired":
            next(n for n in draft["graph"]["nodes"] if n["id"] == "next")["inputs"] = ["missing"]
        elif reason == "budget":
            for i in range(255):
                draft["subgraphs"].append(dict(draft["subgraphs"][0], id=f"other{i}"))
        else:
            body = draft["subgraphs"][0]
            output = next(n for n in body["graph"]["nodes"] if n["id"] == body["output"])
            output.update(op="text_find", inputs=["s", "s"])
            body["graph"]["nodes"].append({"id": "s", "op": {"constant": "あ"}})
        page.evaluate("doc => load(doc, 'Draft')", draft)
        expand()
        before = snapshot()
        append.click()
        assert snapshot() == before, reason
        expect(page.locator("#report")).to_contain_text({
            "missing": "references", "unwired": "wiring", "budget": "256", "unsupported": "parameter",
        }[reason])

    # Adding a sibling while viewing the 32nd level must not count the
    # currently open step as an extra caller of the new definition.
    nested = deepcopy(original)
    layers = nested["subgraphs"]
    for i in range(31):
        child = {"id": f"d{i+1}", "version": 1}
        op = {"sequence": sequence(original)} if i == 30 else {"call": child}
        layers.append({"id": f"d{i}", "version": 1, "output": "next", "graph": {"nodes": [
            {"id": "p", "op": {"param": {"index": 0, "ty": "number"}}},
            {"id": "next", "op": op, "inputs": ["p"]}]}})
    root = next(n for n in nested["graph"]["nodes"] if n["id"] == "next")
    root["op"] = {"call": {"id": "d0", "version": 1}}
    page.evaluate("doc => {load(doc, 'Depth'); go(32); openFrame(node('next'));}", nested)
    page.click("#stepAdd")
    expect(page.locator("#frameBar [aria-current]")).to_have_attribute("data-step", "1")
    assert page.evaluate("defs().length") == 33
    page.evaluate("go(0)")
    run(3)

    assert not errors, errors
    browser.close()
    print("OK: ja/en append sequence steps and cleanup, IME, order, types, undo, save and execution")
