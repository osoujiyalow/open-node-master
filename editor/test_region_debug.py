"""Inspect versioned branch, sequence step and cleanup nodes on the parent canvas."""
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


def fixture(kind, shared=False):
    selector, op = {
        "branch": (True, {"when_true": ref(1), "when_false": ref(2)}),
        "text_branch": ("停止", {"arms": {"測定開始": ref(1), "停止": ref(2)}, "default": ref(3)}),
        "sequence": (10, {"steps": [ref(1)], "cleanup": ref(2)}),
    }[kind]
    owner = {"id": "region", "op": {kind: op}, "inputs": ["selector"]}
    nodes = [{"id": "selector", "op": {"constant": selector}}, owner,
             {"id": "out", "op": "display", "inputs": ["region"]}]
    if shared:
        nodes.append({**owner, "id": "another"})
        owner["after"] = ["another"]
    definitions = []
    for v in range(1, 4 if kind == "text_branch" else 3):
        body = [{"id": "value", "op": {"constant": v}}]
        if kind == "sequence":
            body.extend([{"id": "in", "op": {"param": {"index": 0, "ty": "number"}}},
                         {"id": "sum", "op": "add", "inputs": ["in", "value"]}])
        definitions.append({**ref(v), "output": body[-1]["id"], "graph": {"nodes": body}})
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
    child = card.locator('.branchDiagram > .branchBodyNode[data-body-id="value"]')
    menu = page.locator("#innerDebugMenu")

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def show(v):
        if kind == "sequence":
            if child.is_visible():
                card.locator(".sequenceOverview").click()
            key = "0" if v == 1 else "cleanup"
            card.locator(f'.sequencePreview[data-step="{key}"]').click()
        else:
            card.locator(".branchChoice").select_option(index=v - 1)
        expect(child).to_be_visible()

    def markers(bp, probe, current=False):
        assert child.evaluate("""b => ['hasBreakpoint','hasProbe','debugCurrent']
                              .map(k => b.classList.contains(k))""") == [bp, probe, current]
        assert not card.evaluate("c => c.matches('.hasBreakpoint,.hasProbe')")
        assert snapshot() == before

    def open_menu(v):
        child.click(button="right")
        expect(menu).to_be_visible()
        expect(menu).to_contain_text(f"処理 v{v} / value")
        expect(menu.locator("#innerBreakpoint")).to_be_focused()
        if shared:
            expect(menu).to_contain_text("共有" if lang == "ja" else "shared")

    def debug(action, state="paused"):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")
        return page.evaluate("dbg.at")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind, shared in (("branch", False), ("text_branch", False),
                             ("sequence", False), ("branch", True)):
            page.evaluate("doc => load(doc, '内部デバッグ')", fixture(kind, shared))
            before = snapshot()
            if not page.evaluate("dbg.open"):
                page.click("#debugToggle")
            card.locator(".sequenceExpand" if kind == "sequence" else ".branchExpand").click()
            version = 2 if kind == "text_branch" else 1
            show(version)
            child.focus()
            page.dispatch_event("#search", "compositionstart")
            page.keyboard.press("F9")
            page.keyboard.press("Shift+F9")
            child.click(button="right")
            expect(menu).not_to_be_visible()
            page.dispatch_event("#search", "compositionend")
            markers(False, False)
            child.press("F9")
            markers(True, False)
            child.press("Shift+F9")
            markers(True, True)
            entry = {"graph": ref(version), "id": "value"}
            assert page.evaluate("[...dbg.breaks.values()]") == [entry]
            assert page.evaluate("[...dbg.probes.values()]") == [entry]
            open_menu(version)
            for button in ("#innerBreakpoint", "#innerProbe"):
                expect(menu.locator(button)).to_have_attribute("aria-pressed", "true")
            page.keyboard.press("Escape")
            expect(child).to_be_focused()
            if kind == "text_branch":
                show(1)
                markers(False, False)
            other = version + 1
            show(other)
            markers(False, False)
            for button, flags in (("#innerBreakpoint", (True, False)), ("#innerProbe", (True, True))):
                open_menu(other)
                menu.locator(button).click()
                menu.wait_for(state="detached")
                expect(child).to_be_focused()
                markers(*flags)
            child.press("F9")
            child.press("Shift+F9")
            markers(False, False)
            show(version)
            markers(True, True)
            if kind != "branch":
                continue
            debug("Start")
            paused = debug("Continue")
            assert paused["graph"] == ref(1) and paused["id"] == "value"
            if shared:
                # The other caller runs first. Never highlight this preview as its frame.
                assert page.evaluate("scope") == 1
                expect(page.locator('#nodes [data-id="value"].debugCurrent')).to_be_visible()
                page.select_option("#where", index=0)
                if not child.is_visible():
                    card.locator(".branchExpand").click()
                show(1)
                markers(True, True)
                debug("Stop", "stopped")
            else:
                markers(True, True, True)
                debug("Continue", "done")
                assert page.evaluate("result.outputs.out") == 1
                markers(True, True)
                open_menu(1)
                menu.locator("#innerHistory").click()
                expect(page.locator("#probeSnapshot code")).to_have_text("1")
                page.click("#probeClose")
            assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: ja/en branch, step and cleanup debugging, version isolation, shared calls and IME")
