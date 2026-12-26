"""Inspect an expanded child through the debug menu without editing the graph."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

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
    menu = page.locator("#innerDebugMenu")
    breakpoint = menu.locator("#innerBreakpoint")
    probe = menu.locator("#innerProbe")
    edit = menu.locator("#innerEdit")
    history = menu.locator("#innerHistory")
    close = menu.locator("#innerDebugClose")
    wires = page.locator("#innerWireDialog")
    entry = {"id": "next", "graph": {"id": "step", "version": 1}}

    def snapshot():
        return page.evaluate("str([project, name, scope, undo, redo, dirty])")

    def expand():
        if not child.is_visible():
            loop.locator(".loopExpand").click()
        expect(child).to_be_visible()

    def open_menu(keyboard=False):
        if keyboard:
            child.press("Shift+F10")
        else:
            child.click(button="right")
        expect(menu).to_be_visible()
        expect(breakpoint).to_be_focused()
        expect(menu).to_contain_text("step v1 / next")
        expect(wires).not_to_be_visible()
        expect(page.locator("#menu")).not_to_be_visible()
        assert snapshot() == before

    def returned():
        menu.wait_for(state="detached")
        expect(child).to_be_focused()
        assert snapshot() == before

    def cancel_edit():
        expect(menu).not_to_be_visible()
        expect(wires).to_be_visible()
        expect(wires.locator("button[data-index]")).to_have_count(2)
        page.click("#innerWireCancel")
        wires.wait_for(state="detached")
        assert snapshot() == before

    def debug(action, state="paused"):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")
        assert snapshot() == before

    def inspect(expected):
        frozen = page.evaluate("str([dbg.state, dbg.ticket, dbg.at, dbg.transfers, result])")
        history.click()
        expect(menu).not_to_be_visible()
        expect(page.locator("#probeHistory")).to_be_visible()
        expect(page.locator("#probeSnapshot code")).to_have_text(expected)
        page.click("#probeClose")
        page.locator("#probeHistory").wait_for(state="detached")
        assert page.evaluate("str([dbg.state, dbg.ticket, dbg.at, dbg.transfers, result])") == frozen
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        doc = deepcopy(original)
        if lang == "en":
            page.click("#lang")
            owner = next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")
            owner["op"] = {"while_loop": {"body": entry["graph"], "max_iterations": 5}}
            owner["inputs"] = ["seed"]
            doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                     if n["id"] in ("seed", "loop", "final")]
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '枠内のデバッグ')", doc)
        before = snapshot()
        expand()
        child.click(button="right")
        cancel_edit()
        child.press("Shift+F10")
        cancel_edit()

        page.click("#debugToggle")
        expand()
        page.dispatch_event("#search", "compositionstart")
        child.click(button="right")
        child.press("Shift+F10")
        expect(menu).not_to_be_visible()
        expect(wires).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")
        open_menu()
        labels.add((breakpoint.inner_text(), probe.inner_text(), close.inner_text()))
        expect(history).not_to_be_visible()
        expect(breakpoint).to_have_attribute("aria-pressed", "false")
        expect(probe).to_have_attribute("aria-pressed", "false")
        page.keyboard.press("Escape")
        returned()

        open_menu(keyboard=True)
        edit.click()
        cancel_edit()
        open_menu()
        breakpoint.click()
        returned()
        assert page.evaluate("[...dbg.breaks.values()]") == [entry]
        open_menu(keyboard=True)
        expect(breakpoint).to_have_attribute("aria-pressed", "true")
        probe.click()
        returned()
        assert page.evaluate("[...dbg.probes.values()]") == [entry]
        debug("Start")
        debug("Continue")
        debug("Continue")
        assert page.evaluate("dbg.at.inputs") == [3, 1]
        open_menu()
        expect(probe).to_have_attribute("aria-pressed", "true")
        expect(edit).not_to_be_visible()
        inspect("3")
        open_menu(keyboard=True)
        breakpoint.click()
        returned()
        page.evaluate("""() => {
          debugCommand('continue');
          document.querySelector('.loopBodyNode[data-body-id="next"]')
            .dispatchEvent(new MouseEvent('contextmenu', {bubbles:true, cancelable:true}));
          if ($('innerDebugMenu')) throw Error('opened during execution');
        }""")
        page.wait_for_function("dbg.state === 'done'")
        assert page.evaluate("result.outputs.final") == 5
        open_menu()
        expect(edit).to_be_visible()
        inspect("5")
        open_menu()
        probe.click()
        returned()
        open_menu(keyboard=True)
        expect(history).not_to_be_visible()
        close.click()
        returned()
        page.evaluate("selected = new Set(['loop'])")
        open_menu()
        edit.click()
        wires.locator('[data-index="0"]').click()
        expect(child).to_be_focused()
        changed = snapshot()
        assert changed != before
        page.keyboard.press("Delete")
        assert snapshot() == changed
        page.click("#undo")
        page.click("#debugToggle")
        expand()
        before = snapshot()
        child.click(button="right")
        cancel_edit()

    shared = deepcopy(original)
    owner = next(n for n in shared["graph"]["nodes"] if n["id"] == "loop")
    shared["graph"]["nodes"].append({**owner, "id": "other"})
    page.evaluate("doc => load(doc, '共有の定義')", shared)
    before = snapshot()
    page.click("#debugToggle")
    expand()
    open_menu()
    expect(edit).not_to_be_visible()
    probe.click()
    returned()
    assert page.evaluate("[...dbg.probes.values()]") == [entry]
    assert len(labels) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en loop debug menu, focus, IME, edit fallback, shared and paused read-only")
