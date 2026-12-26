"""Inspect a single sequence occurrence inline and navigate its exact body offline."""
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


def body(name, version, result):
    return {"id": name, "version": version, "output": result, "graph": {"nodes": [
        {"id": "in", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "one", "op": {"constant": 1}},
        {"id": result, "op": "add", "inputs": ["in", "one"]},
    ]}}


# Two different occurrences of the same version on page two. The first
# definition deliberately shares its name but differs in version and node ID.
ref = {"id": "計測", "version": 2}
project = {
    "schema_version": 2,
    "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 17}},
        {"id": "run", "op": {"sequence": {
            "steps": [ref] * 112, "cleanup": {"id": "終了", "version": 1},
        }}, "inputs": ["seed"]},
        {"id": "result", "op": "display", "inputs": ["run"]},
    ]},
    "subgraphs": [body("計測", 1, "old"), body("計測", 2, "加算"), body("終了", 1, "解放")],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="run"]')
    view = card.locator(".inlineSequenceBody")
    detail = view.locator(".sequenceDetail")
    overview = card.locator(".sequenceOverview")
    back = page.locator("#frameBack")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def preview(key):
        return card.locator(f'.sequencePreview[data-step="{key}"]')

    def viewport():
        return view.evaluate("""v => [scale, dx, dy, v.scrollLeft,
            ...Array.from(v.querySelectorAll('.sequenceStep'), b => b.dataset.step)]""")

    def check_detail(result):
        expect(detail).to_have_count(1)
        expect(detail).to_be_visible()
        expect(overview).to_be_visible()
        expect(detail.locator(".branchDiagram")).to_have_count(1)
        assert page.evaluate("[scope,frameTrail().length]") == [0, 0]
        assert snapshot() == before
        nodes = detail.locator(".branchBodyNode[data-body-id]")
        assert sorted(nodes.evaluate_all("ns=>ns.map(n=>n.dataset.bodyId)")) == ["in", "one", result]
        paths = detail.locator("svg path[data-source][data-target]")
        assert sorted(paths.evaluate_all("""ps=>ps.map(p=>[
            p.dataset.source, p.dataset.target, p.dataset.index, p.getTotalLength()>0])""")) == [
            ["in", result, "0", True], ["one", result, "1", True],
        ]

    def visit(key, graph, version, result):
        target = preview(key)
        target.evaluate("""b => {
            const v = b.closest('.inlineSequenceBody');
            const scaleX = v.getBoundingClientRect().width / v.offsetWidth;
            v.scrollLeft += (b.getBoundingClientRect().left - v.getBoundingClientRect().left) / scaleX - 71;
        }""")
        original = viewport()
        assert original[3] > 0 and original[4] == "100", original
        page.dispatch_event("#search", "compositionstart")
        target.evaluate("b=>b.click()")
        assert not detail.is_visible()
        page.dispatch_event("#search", "compositionend")
        target.click()
        check_detail(result)
        node = detail.locator(f'.branchBodyNode[data-body-id="{result}"]')
        page.dispatch_event("#search", "compositionstart")
        node.evaluate("b=>b.click()")
        overview.evaluate("b=>b.click()")
        check_detail(result)
        page.dispatch_event("#search", "compositionend")
        node.click()
        expect(back).to_be_visible()
        assert page.evaluate("[current().id,current().version,[...selected]]") == [graph, version, [result]]
        expect(page.locator("#frameBar [aria-current]")).to_have_attribute("data-step", key)
        back.click()
        check_detail(result)
        # A second visit from the restored preview must still open the same
        # occurrence, not the first reference to this shared graph.
        if key == "108":
            node.click()
            expect(page.locator("#frameBar [aria-current]")).to_have_attribute("data-step", key)
            back.click()
            check_detail(result)
        overview.click()
        expect(detail).not_to_be_visible()
        expect(target).to_be_visible()
        assert viewport() == original, (key, original, viewport())
        assert snapshot() == before

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '順次の内部')", project)
        saved = save()
        before = snapshot()
        card.locator(".sequenceExpand").click()
        card.locator(".sequenceNext").click()
        page.click("#out")
        visit("104", "計測", 2, "加算")
        visit("108", "計測", 2, "加算")
        visit("cleanup", "終了", 1, "解放")
        assert save() == saved
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.result") == 129, page.inner_text("#report")

        # All three rows of the warmup example fit in the compact preview.
        page.select_option("#example", label="warmup")
        card.locator(".sequenceExpand").click()
        preview("0").click()
        expect(detail.locator(".branchBodyNode")).to_have_count(4)
        assert detail.locator(".branchStage").evaluate(
            "s => s.scrollHeight === s.clientHeight && s.scrollWidth === s.clientWidth")
        overview.click()

        missing = deepcopy(project)
        missing["subgraphs"] = missing["subgraphs"][:1]
        page.evaluate("doc => load(doc, '参照切れ')", missing)
        before = snapshot()
        card.locator(".sequenceExpand").click()
        expect(preview("0")).to_be_disabled()
        card.locator(".sequenceNext").click()
        expect(preview("cleanup")).to_be_disabled()
        assert not detail.is_visible() and snapshot() == before
    assert not errors, errors
    browser.close()
print("OK: bilingual sequence detail, exact step and version, wiring, IME, cleanup, paging and save")
