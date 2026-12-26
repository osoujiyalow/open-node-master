"""DBG-010: count observed transfers by graph version and socket inside a loop."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(example, kind, shared=False):
    doc = deepcopy(example)
    body = doc["subgraphs"][0]
    children = body["graph"]["nodes"]
    # A prerequisite and a value wire share endpoints, and one source feeds
    # both slots on another child. Neither case can be resolved by IDs alone.
    next(n for n in children if n["id"] == "next")["after"] = ["one"]
    children.append({"id": "twice", "op": "add", "inputs": ["one", "one"]})
    owner = next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")
    if kind == "while":
        owner["op"] = {"while_loop": {"body": {"id": "step", "version": 1},
                                      "max_iterations": 5}}
        owner["inputs"] = ["seed"]
        doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                 if n["id"] in ("seed", "loop", "final")]
    other = deepcopy(owner)
    other["id"] = "other"
    if not shared:
        # This version stops on its first iteration, not its third.
        second = deepcopy(body)
        second["version"] = 2
        next(n for n in second["graph"]["nodes"] if n["id"] == "limit")["op"]["constant"] = 0
        doc["subgraphs"].append(second)
        other["op"][kind + "_loop"]["body"]["version"] = 2
    doc["graph"]["nodes"].append(other)
    return doc


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    original = page.evaluate("project")
    stage = page.locator("#nodes .inlineLoop .loopDiagramStage")
    paths = stage.locator("svg > path")
    order = stage.locator("svg > path.order")

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo, scope])")

    def expand(name):
        loop = page.locator(f'#nodes [data-id="{name}"]')
        if not loop.locator(".loopDiagramStage").is_visible():
            loop.locator(".loopExpand").click()
        expect(loop.locator(".loopDiagramStage")).to_be_visible()
        expect(paths).to_have_count(7)
        expect(order).to_have_count(1)
        assert snapshot() == before

    def debug(action, state):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")
        assert snapshot() == before

    def clear():
        expect(stage.locator("svg path[data-transfers], svg path.debugEdge, title.transferHint")).to_have_count(0)
        titles = stage.locator(".loopBodyNode").evaluate_all("bs => bs.map(b => b.title)")
        assert all("通過回数" not in text and "Transfers" not in text for text in titles)

    def counts(expected, language):
        expect(stage.locator("svg > path.debugEdge[data-transfers]")).to_have_count(6)
        assert order.get_attribute("data-transfers") is None
        assert not order.evaluate("p => p.classList.contains('debugEdge')")
        expect(order.locator("title.transferHint")).to_have_count(0)
        for target, sources in [("next", ["state", "one"]), ("done", ["next", "limit"]),
                                ("twice", ["one", "one"])]:
            child = stage.locator(f'.loopBodyNode[data-body-id="{target}"]')
            for i, source in enumerate(sources):
                edge = stage.locator(f'svg > path[data-source="{source}"][data-target="{target}"]'
                                     f'[data-index="{i}"]:not(.order)')
                expect(edge).to_have_attribute("data-transfers", str(expected))
                expect(edge).to_have_css("stroke", "rgb(7, 138, 119)")
                title = edge.locator("title.transferHint")
                label = (f"入力 {i+1} · 通過回数 {expected} 回" if language == "ja"
                         else f"Input {i+1} · Transfers {expected}")
                expect(title).to_have_text(label)
                assert title.evaluate("t => t.namespaceURI") == "http://www.w3.org/2000/svg"
                assert child.get_attribute("title").count(label) == 1
                assert child.get_attribute("aria-description").count(label) == 1
        assert snapshot() == before

    for lang, kind in [("ja", "for"), ("en", "while")]:
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '内部配線')", fixture(original, kind))
        before = snapshot()
        expand("loop")
        clear()
        page.click("#debugToggle")
        debug("Start", "paused")
        expand("loop")
        clear()
        debug("Continue", "done")
        assert page.evaluate("result.outputs.final") == 5
        expand("loop")
        counts(3, lang)
        expand("other")
        counts(1, lang)
        expand("loop")
        counts(3, lang)
        page.click("#lang")
        counts(3, "en" if lang == "ja" else "ja")
        page.click("#lang")
        counts(3, lang)
        debug("Start", "paused")
        expand("loop")
        clear()
        debug("Stop", "stopped")

        # Six observations belong to the definition, not to either caller alone.
        page.evaluate("doc => load(doc, '共有本体')", fixture(original, kind, shared=True))
        before = snapshot()
        page.click("#debugToggle")
        debug("Start", "paused")
        debug("Continue", "done")
        assert page.evaluate("dbg.transfers.filter(e => e.target === 'next' && e.index === 0).length") == 6
        for name in ("loop", "other"):
            expand(name)
            clear()

    assert not errors, errors
    browser.close()
    print("OK: ja/en For/While observed counts, repeated slots, order, version, reset and sharing")
