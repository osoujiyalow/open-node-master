"""UI-002, UI-020. Momentary input and input lock without persistent edits."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
project = {
    "schema_version": 2, "subgraphs": [], "layout": {},
    "graph": {"nodes": [
        {"id": "flag", "op": {"constant": False}},
        {"id": "out", "op": "display", "inputs": ["flag"]},
    ]},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.holdEvents = [];
        window.toggleEvents = 0;
        document.addEventListener("onm-hold", e => {
            if (!(e instanceof CustomEvent) || !e.target.matches("button.holdButton"))
                throw Error("Unexpected hold event");
            window.holdEvents.push(e.detail);
        });
        document.addEventListener("change", e => {
            if (e.target.matches('input[role=switch]')) window.toggleEvents++;
        });
        document.addEventListener("pointerdown", e => {
            if (e.target.closest(".holdButton")) window.holdPointer = e.pointerId;
        }, true);
    }""")
    row = page.locator('.dash-field[data-input="flag"]')
    switch = row.locator('input[role="switch"]')
    hold = row.locator("button.holdButton")
    lock = row.locator("button.lockInput")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def check(sequence):
        events = page.evaluate("window.holdEvents")
        assert events == sequence and all(type(v) is bool for v in events), events
        assert switch.is_checked() == sequence[-1]
        assert hold.get_attribute("aria-pressed") == str(sequence[-1]).lower()
        assert snapshot() == before
        assert not page.evaluate("dashboardDrafts.has(node('flag'))")
        assert page.evaluate("window.toggleEvents") == 0

    def press_pointer():
        page.evaluate("window.holdEvents = []")
        hold.hover()
        page.mouse.down()
        check([True])

    def press_key():
        page.evaluate("window.holdEvents = []")
        hold.focus()
        page.keyboard.down("Space")
        page.keyboard.down("Space")
        check([True])

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '押下 / Hold')", project)
        page.click("#front")
        page.evaluate("window.toggleEvents = 0")
        before = snapshot()
        labels.add(hold.inner_text())
        assert switch.is_enabled() and not switch.is_checked() and hold.is_enabled()

        press_pointer()
        page.mouse.up()
        check([True, False])

        press_pointer()
        hold.evaluate("""button => {
            for (const type of ["pointerdown", "pointercancel"])
                button.dispatchEvent(new PointerEvent(type, {
                    bubbles:true, pointerId:window.holdPointer, button:0,
                    pointerType:'mouse', isPrimary:true, buttons:type === 'pointerdown' ? 1 : 0
                }));
        }""")
        check([True, False])
        page.mouse.up()
        check([True, False])

        press_key()
        page.keyboard.up("Space")
        check([True, False])
        press_key()
        lock.focus()
        check([True, False])
        page.keyboard.up("Space")
        check([True, False])

        press_key()
        page.keyboard.press("Escape")
        page.keyboard.up("Space")
        check([True, False])

        press_pointer()
        page.evaluate("dashboard()")
        page.mouse.up()
        check([True, False])

        press_pointer()
        hold.evaluate("button => { button.disabled = true; }")
        page.wait_for_function("window.holdEvents.length === 2")
        check([True, False])
        page.mouse.up()
        check([True, False])
        page.evaluate("dashboard()")

        press_key()
        page.keyboard.press("r")
        page.keyboard.up("Space")
        page.wait_for_function("!job")
        check([True, False])
        assert page.evaluate("result?.outputs?.out") is True
        assert "flag" in page.inner_text(".heldNotice")
        page.click("#diagram")
        assert "flag" in page.inner_text("#report .heldSummary")
        page.click("#front")
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.out") is False
        assert not page.locator(".heldNotice").count()
        assert snapshot() == before

        lock.click()
        assert lock.get_attribute("aria-pressed") == "true"
        assert switch.is_disabled() and hold.is_disabled()
        page.evaluate("window.holdEvents = []")
        switch.evaluate("el => el.click()")
        hold.evaluate("el => el.click()")
        assert not switch.is_checked()
        assert page.evaluate("[window.toggleEvents, window.holdEvents]") == [0, []]
        assert snapshot() == before and not page.evaluate("dashboardDrafts.has(node('flag'))")

        # External data is still displayed on a locked control.
        page.evaluate("() => { node('flag').op.constant = true; dashboard(); }")
        assert switch.is_disabled() and switch.is_checked() and hold.is_disabled()
        assert lock.get_attribute("aria-pressed") == "true"
        assert page.evaluate("[window.toggleEvents, window.holdEvents]") == [0, []]
        lock.click()
        assert lock.get_attribute("aria-pressed") == "false"
        assert switch.is_enabled() and switch.is_checked() and hold.is_disabled()
        page.evaluate("() => { node('flag').op.constant = false; dashboard(); }")
        assert hold.is_enabled() and not switch.is_checked()
        assert snapshot() == before and not page.evaluate("dashboardDrafts.has(node('flag'))")
        page.click("#diagram")

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en hold, repeat, cancel, blur, disable, lock, external data and clean history")
