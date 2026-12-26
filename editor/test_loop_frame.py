"""Wire For and While boundaries in both languages using the offline WASM engine."""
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

    def check():
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def open_frame(node):
        page.dblclick(f'#nodes [data-id="{node}"]')
        page.wait_for_selector("#frameApply")

    def terminal(role):
        return page.locator(f'.loopFrame button.loopTerminal[data-role="{role}"]')

    def output(node):
        page.click(f'#nodes [data-id="{node}"] .out')

    labels = []
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="energy")
        original = [5, 11, 18, 24]
        assert run()["history_j"] == original
        open_frame("integral")
        for role in ("count", "initial", "index", "output"):
            assert terminal(role).is_visible(), role
        assert not terminal("stop").count()
        labels.append(terminal("output").inner_text())

        terminal("count").click()
        assert page.evaluate("document.activeElement.id") == "frameCount"
        terminal("initial").click()
        page.click('#nodes [data-id="total"] .pin[data-index="1"]')
        assert page.evaluate("node('total').inputs") == ["prior", "prior"]
        check()
        assert run()["history_j"] == [0, 0, 0, 0]
        page.click("#undo")
        assert page.evaluate("node('total').inputs") == ["prior", "increment"]

        # Replace the incoming accumulator by the iteration number.
        terminal("index").drag_to(page.locator('#nodes [data-id="total"] .pin[data-index="0"]'))
        assert page.evaluate("node('total').inputs") == ["index", "increment"]
        check()
        assert run()["history_j"] == [5, 7, 9, 9]
        page.click("#undo")
        assert page.evaluate("node('total').inputs") == ["prior", "increment"]
        check()
        assert run()["history_j"] == original

        # Return only the energy of this interval, then restore the sum.
        page.locator('#nodes [data-id="increment"] .out').drag_to(terminal("output"))
        assert page.input_value("#frameOutput") == "increment"
        check()
        assert run()["history_j"] == [5, 6, 7, 6]
        page.click("#undo")
        assert page.input_value("#frameOutput") == "total"
        check()
        assert run()["history_j"] == original

        page.select_option("#example", label="warmup")
        assert run()["reading_c"] == [27.5, 0.5]
        open_frame("run")
        assert not page.locator(".loopFrame").count()
        open_frame("settled")
        assert terminal("stop").is_visible()
        assert not terminal("count").count()
        assert page.input_value("#frameStop") == "done"
        before = page.evaluate("[str(project), undo.length]")
        output("next")
        terminal("stop").click()
        page.wait_for_selector("#report.error")
        assert ("真偽値" if language == "ja" else "Boolean") in page.inner_text("#report")
        assert page.evaluate("[str(project), undo.length]") == before
        assert page.input_value("#frameStop") == "done"
        check()

        # A separate true source stops after exactly one iteration. Reconnecting
        # the existing "done" output would not prove that the binding changed.
        page.fill("#search", "constant")
        page.locator("#palette button").first.click()
        page.fill("#constantValue", "true")
        page.click("#panel .primary")
        output("constant1")
        terminal("stop").click()
        assert page.input_value("#frameStop") == "constant1"
        check()
        assert run()["reading_c"] == [24, 4]
        page.click("#undo")
        assert page.input_value("#frameStop") == "done"
        check()
        assert run()["reading_c"] == [27.5, 0.5]
        page.fill("#search", "")

    assert labels[0] != labels[1], labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en loop terminals, rewiring, stop type, validation, execution and undo")
