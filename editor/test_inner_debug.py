"""Debug a child from its expanded parent loop, preserving graph-qualified controls."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def fixture(example, kind):
    doc = deepcopy(example)
    body = doc["subgraphs"][0]
    doc["subgraphs"].append({**deepcopy(body), "version": 2})
    owner = next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")
    if kind == "while":
        owner["op"] = {"while_loop": {"body": {"id": "step", "version": 1},
                                      "max_iterations": 5}}
        owner["inputs"] = ["seed"]
        doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                 if n["id"] in ("seed", "loop", "final")]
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
    loop = page.locator('#nodes [data-id="loop"]')
    child = loop.locator('.loopBodyNode[data-body-id="next"]')
    key = {"id": "next", "graph": {"id": "step", "version": 1}}

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def expand():
        if not child.is_visible():
            loop.locator(".loopExpand").click()
        expect(child).to_be_visible()

    def markers(bp, probe, current=False):
        actual = child.evaluate("""b => ['hasBreakpoint','hasProbe','debugCurrent']
            .map(k => b.classList.contains(k))""")
        assert actual == [bp, probe, current], actual
        assert page.evaluate("scope") == 0
        assert page.evaluate("[...dbg.breaks.values()]") == ([key] if bp else [])
        assert page.evaluate("[...dbg.probes.values()]") == ([key] if probe else [])
        assert snapshot() == before

    def debug(action, state="paused"):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")
        assert snapshot() == before
        return page.evaluate("dbg.at")

    for lang, kind in [("ja", "for"), ("en", "while")]:
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '内部デバッグ')", fixture(original, kind))
        before = snapshot()
        expand()
        markers(False, False)
        child.focus()
        page.dispatch_event("#search", "compositionstart")
        page.keyboard.press("F9")
        page.keyboard.press("Shift+F9")
        page.dispatch_event("#search", "compositionend")
        child.dispatch_event("keydown", {"key": "F9", "isComposing": True})
        child.dispatch_event("keydown", {"key": "F9", "shiftKey": True, "repeat": True})
        child.dispatch_event("keydown", {"key": "F9", "repeat": True})
        child.press("Control+F9")
        markers(False, False)

        # A keyboard shortcut must not edit debugger state while choosing a wire.
        loop.locator('.innerOutput[data-body-id="one"]').click()
        assert loop.evaluate("e => e.classList.contains('choosingInnerWire')")
        child.press("F9")
        child.press("Shift+F9")
        markers(False, False)
        page.keyboard.press("Escape")
        page.click('#nodes [data-id="seed"] .pin.out')
        assert page.evaluate("wire") == "seed"
        child.press("F9")
        child.press("Shift+F9")
        markers(False, False)
        page.keyboard.press("Escape")

        child.press("F9")
        expect(child).to_be_focused()
        markers(True, False)
        child.press("Shift+F9")
        markers(True, True)
        assert "F9" in child.get_attribute("title")
        assert not loop.evaluate("e => e.matches('.hasBreakpoint,.hasProbe')")

        # Version 2 has the same node ID. Neither flag belongs to it.
        page.select_option("#where", index=2)
        other = page.locator('#nodes [data-id="next"]')
        expect(other).to_be_visible()
        assert not other.evaluate("e => e.matches('.hasBreakpoint,.hasProbe')")
        page.select_option("#where", index=0)
        expand()
        markers(True, True)
        debug("Start")
        first = debug("Continue")
        assert first["graph"] == key["graph"] and first["id"] == "next"
        assert first["inputs"] == [2, 1]
        markers(True, True, True)
        expect(child).to_be_in_viewport()
        second = debug("Continue")
        assert second["inputs"] == [3, 1] and second["frame"] != first["frame"]
        markers(True, True, True)
        assert ("直近の値" if lang == "ja" else "Latest value") in child.get_attribute("title")

        # An explicit Watch jump still navigates to the full body while suspended.
        page.click("#watch-tab-probes")
        page.click('#watch-probes tr[data-node="next"] [data-action="locate"]')
        assert page.evaluate("[scope, [...selected], dbg.state]") == [1, ["next"], "paused"]
        expect(page.locator('#nodes [data-id="next"].debugCurrent')).to_be_visible()
        page.select_option("#where", index=0)
        expand()
        markers(True, True, True)
        child.press("F9")
        markers(False, True, True)
        debug("Continue", "done")
        assert page.evaluate("result.outputs.final") == 5
        markers(False, True)
        child.press("Shift+F9")
        markers(False, False)
        assert snapshot() == before

    # Another caller can reach the same definition first. Keep the graph-level
    # breakpoint, but do not attribute that pause to the expanded loop.
    shared = fixture(original, "for")
    owner = next(n for n in shared["graph"]["nodes"] if n["id"] == "loop")
    shared["graph"]["nodes"].append({**deepcopy(owner), "id": "another"})
    owner["after"] = ["another"]
    page.evaluate("doc => load(doc, '共有の定義')", shared)
    before = snapshot()
    expand()
    child.press("F9")
    markers(True, False)
    debug("Start")
    paused = debug("Continue")
    assert paused["id"] == "next" and paused["graph"] == key["graph"]
    assert page.evaluate("scope") == 1
    expect(page.locator('#nodes [data-id="next"].debugCurrent')).to_be_visible()
    page.select_option("#where", index=0)
    expand()
    markers(True, False, False)
    debug("Stop", "stopped")
    assert not errors, errors
    browser.close()
    print("OK: ja/en expanded For/While debugging, pause/jump, graph versions, IME and wiring")
