"""Exercise the parent diagram's stop control for both loop kinds offline."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    early = page.locator("#frameEarlyExit")
    stop = page.locator("#frameStop")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def enter(owner, body, enabled=True):
        card = page.locator(f'#nodes [data-id="{owner}"]')
        button = card.locator("button.loopStopButton")
        before = snapshot()
        context = page.evaluate("[scope, frameTrail().length]")
        if not button.is_visible():
            card.locator("button.loopExpand").click()
        button.wait_for(state="visible")
        active = ("真で停止", "Stop if true")
        inactive = ("早期終了", "Early exit")
        assert (active if enabled else inactive)[language == "en"] in button.inner_text()
        if enabled:
            assert "done" in button.get_attribute("title")
        if owner == "settled":
            assert "12" in button.get_attribute("title")

        # A pending wire must not carry its source into the child graph.
        card.locator(".pin.out").click()
        assert page.evaluate("wire") == owner
        assert button.is_disabled()
        button.evaluate("b => b.click()")
        assert page.evaluate("[scope, frameTrail().length]") == context
        assert page.evaluate("wire") == owner
        page.keyboard.press("Escape")
        assert button.is_enabled()

        page.dispatch_event("#search", "compositionstart")
        button.evaluate("b => b.click()")
        assert page.evaluate("[scope, frameTrail().length]") == context
        page.dispatch_event("#search", "compositionend")
        assert snapshot() == before

        button.click()
        focus_id = "frameStop" if enabled else "frameEarlyExit"
        page.wait_for_function("id => document.activeElement.id === id", arg=focus_id)
        assert page.evaluate("current().id") == body
        assert stop.input_value() == "done"
        assert stop.is_enabled() == enabled
        assert snapshot() == before

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="warmup")
        saved = save()
        before = snapshot()
        page.dblclick('#nodes [data-id="run"]')
        assert page.evaluate("current().id") == "heat"
        enter("settled", "approach")
        assert page.input_value("#frameMax") == "12"
        assert not early.count()
        assert run()["reading_c"] == [27.5, 0.5]
        page.click("#frameBack")
        assert page.evaluate("current().id") == "heat"
        page.click("#frameBack")
        assert snapshot() == before
        assert save() == saved

        page.select_option("#example", label="early_exit")
        original = page.evaluate("project")
        limited = {"completed": 3, "history": [3, 4, 5], "final": 5}
        full = {"completed": 5, "history": [3, 4, 5, 6, 7], "final": 7}
        assert run() == limited
        saved = save()
        before = snapshot()
        enter("loop", "step")
        assert early.is_checked()
        page.click("#frameBack")
        assert snapshot() == before
        assert save() == saved

        enter("loop", "step")
        early.uncheck()
        assert stop.is_disabled()
        page.click("#frameApply")
        assert run() == full
        page.click("#frameBack")
        enter("loop", "step", enabled=False)
        assert not early.is_checked()
        page.click("#undo")
        assert run() == limited
        page.click("#redo")
        assert run() == full

        # A normal For has no configured stop, even if its body computes a Bool.
        page.evaluate("""doc => {
            delete doc.graph.nodes.find(n => n.id === 'loop').op.for_loop.early_exit;
            doc.subgraphs.find(d => d.id === 'step').stop = null;
            load(doc, '通常のFor');
        }""", original)
        assert run() == full
        before = snapshot()
        card = page.locator('#nodes [data-id="loop"]')
        card.locator("button.loopExpand").click()
        page.click('#nodes [data-id="seed"]')
        assert page.evaluate("[...selected]") == ["seed"]
        control = card.locator("button.loopStopButton")
        control.focus()
        page.keyboard.press("Delete")
        assert snapshot() == before
        assert page.evaluate("[...selected]") == ["seed"]
        assert control.evaluate("b => b === document.activeElement")
        page.keyboard.press("Enter")
        page.wait_for_function("document.activeElement.id === 'frameEarlyExit'")
        assert page.evaluate("current().id") == "step"
        assert not early.is_checked()
        assert stop.is_disabled() and stop.input_value() == ""
        early.check()
        stop.select_option(value="done")
        assert snapshot() == before
        page.click("#frameApply")
        assert run() == limited
        page.click("#undo")
        assert page.evaluate("current().stop == null")
        assert run() == full

    assert not errors, errors
    browser.close()
    print("OK: ja/en For and While stop focus, IME, wiring, save stability and early exit")
