"""DBG-010: show observed transfers only in an unambiguous region preview."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def ref(version):
    return {"id": "処理", "version": version}


def fixture(kind, shared):
    selector, spec = {
        "branch": (True, {"when_true": ref(1), "when_false": ref(2)}),
        "text_branch": ("測定開始", {"arms": {"停止": ref(1), "測定開始": ref(2)}, "default": ref(3)}),
        "sequence": (10, {"steps": [ref(1)], "cleanup": ref(2)}),
    }[kind]
    owner = {"id": "region", "op": {kind: spec}, "inputs": ["selector"]}
    nodes = [{"id": "selector", "op": {"constant": selector}}, owner,
             {"id": "out", "op": "display", "inputs": ["region"]}]
    if shared:
        if kind == "sequence":
            # The two steps share a definition, but cleanup remains private.
            spec["steps"].append(ref(1))
        else:
            nodes.append({**owner, "id": "other"})
            owner["after"] = ["other"]

    # Both data sockets and the order edge have identical node IDs.
    # Every definition version uses those same IDs too.
    first = {"param": {"index": 0, "ty": "number"}} if kind == "sequence" else {"constant": 10}
    definitions = [{**ref(v), "output": "sum", "graph": {"nodes": [
        {"id": "seed", "op": first},
        {"id": "value", "op": {"constant": v}},
        {"id": "twice", "op": "add", "inputs": ["value", "value"], "after": ["value"]},
        {"id": "sum", "op": "add", "inputs": ["seed", "twice"]},
    ]}} for v in range(1, 4 if kind == "text_branch" else 3)]
    return {"schema_version": 2, "layout": {}, "subgraphs": definitions, "graph": {"nodes": nodes}}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="region"]')
    stage = card.locator(".branchDiagram")
    order = stage.locator("svg > path.order")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def show(index):
        toggle = card.locator(".sequenceExpand" if kind == "sequence" else ".branchExpand")
        if toggle.get_attribute("aria-expanded") == "false":
            toggle.click()
        if kind == "sequence":
            if stage.is_visible():
                card.locator(".sequenceOverview").click()
            card.locator(f'.sequencePreview[data-step="{index}"]').click()
        else:
            card.locator(".branchChoice").select_option(value=str(index))
        expect(stage).to_be_visible()
        expect(stage.locator("svg > path")).to_have_count(5)
        expect(order).to_have_count(1)
        assert snapshot() == before

    def debug(action, state):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")
        assert snapshot() == before

    def clear():
        expect(stage).to_be_visible()
        expect(stage.locator("path.debugEdge, path[data-transfers], title.transferHint")).to_have_count(0)
        hints = stage.locator(".branchBodyNode").evaluate_all(
            "bs => bs.map(b => b.title + ' ' + b.getAttribute('aria-description'))")
        assert all("通過回数" not in hint and "Transfers" not in hint for hint in hints), hints
        assert snapshot() == before

    def counts(language):
        expect(stage.locator("svg > path.debugEdge[data-transfers]")).to_have_count(4)
        assert not order.evaluate("p => p.matches('.debugEdge,[data-transfers]')")
        expect(order.locator("title.transferHint")).to_have_count(0)
        for target, sources in (("twice", ("value", "value")), ("sum", ("seed", "twice"))):
            child = stage.locator(f'.branchBodyNode[data-body-id="{target}"]')
            for i, source in enumerate(sources):
                edge = stage.locator(f'svg > path[data-source="{source}"][data-target="{target}"]'
                                     f'[data-index="{i}"]:not(.order)')
                expect(edge).to_have_attribute("data-transfers", "1")
                label = (f"入力 {i+1} · 通過回数 1 回" if language == "ja"
                         else f"Input {i+1} · Transfers 1")
                expect(edge).to_have_css("stroke", "rgb(7, 138, 119)")
                title = edge.locator("title.transferHint")
                expect(title).to_have_text(label)
                assert title.evaluate("t => t.namespaceURI") == "http://www.w3.org/2000/svg"
                for attr in ("title", "aria-description"):
                    assert child.get_attribute(attr).count(label) == 1
        assert snapshot() == before

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind in ("branch", "text_branch", "sequence"):
            active = 1 if kind == "text_branch" else 0
            for shared in (False, True):
                page.evaluate("doc => load(doc, '通過回数')", fixture(kind, shared))
                saved = save()
                before = snapshot()
                if not page.evaluate("dbg.open"):
                    page.click("#debugToggle")
                show(active)
                clear()
                debug("Start", "paused")
                if not stage.is_visible():
                    show(active)
                clear()
                debug("Continue", "done")
                expected = 14 if active or (kind == "sequence" and shared) else 12
                assert page.evaluate("result.outputs") == {"out": expected}
                # A shared definition has real observations, but there is no
                # unique attribution to one caller or one step occurrence.
                observed = page.evaluate("""v => dbg.transfers.filter(e =>
                    e.graph?.id === "処理" && e.graph.version === v &&
                    e.target === "twice" && e.index === 0).length""", active + 1)
                assert observed == (2 if shared else 1)
                if shared:
                    clear()
                    if kind == "sequence":
                        show(1)
                        clear()
                        show("cleanup")
                        counts(lang)
                else:
                    counts(lang)
                    if kind == "sequence":
                        show("cleanup")
                        counts(lang)
                    else:
                        show(1 - active)
                        clear()
                        if kind == "text_branch":
                            show(2)
                            clear()
                    # Switching previews must refresh counts without another run.
                    show(active)
                    counts(lang)
                    page.click("#lang")
                    counts("en" if lang == "ja" else "ja")
                    page.click("#lang")
                    counts(lang)
                    debug("Start", "paused")
                    if not stage.is_visible():
                        show(active)
                    clear()
                    debug("Stop", "stopped")
                assert save() == saved and snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en branch, step and cleanup transfer counts, slots, sharing, versions and save")
