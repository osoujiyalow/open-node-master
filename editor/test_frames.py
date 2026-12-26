"""Exercise frame edits against the offline WASM engine. IME events are synthetic."""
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

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def open_frame(node):
        page.dblclick(f'#nodes [data-id="{node}"]')
        page.wait_for_selector("#frameApply")

    # Replace the cumulative state by the energy for the current interval.
    page.select_option("#example", label="energy")
    assert run()["history_j"] == [5, 11, 18, 24]
    open_frame("integral")
    page.select_option("#frameOutput", value="increment")
    page.click("#frameApply")
    page.click("#frameBack")
    assert run()["history_j"] == [5, 6, 7, 6]

    # Enter the While inside the first Sequence step and return to its caller.
    page.select_option("#example", label="warmup")
    assert run()["reading_c"] == [27.5, 0.5]
    open_frame("run")
    page.click("#stepAdd")
    assert page.locator("#frameBar [data-step]").count() == 4
    page.click("#stepLeft")
    assert page.locator("#frameBar [aria-current]").get_attribute("data-step") == "0"
    page.click("#undo")
    assert page.locator("#frameBar [aria-current]").get_attribute("data-step") == "1"
    page.click("#redo")
    page.click("#stepRemove")
    assert page.locator("#frameBar [data-step]").count() == 3
    assert run()["reading_c"] == [27.5, 0.5]
    open_frame("settled")
    page.fill("#frameMax", "1")
    page.click("#frameApply")
    page.click("#run")
    page.wait_for_selector("#report.error")
    assert "ITERATION_LIMIT" in page.inner_text("#report")
    page.fill("#frameMax", "2")
    page.select_option("#frameOutput", value="target")
    page.click("#frameApply")
    page.click("#frameBack")
    assert run()["reading_c"] == [28, 0]

    # Change only the second step to return the residual instead of the pair.
    page.click('#frameBar [data-step="1"]')
    page.select_option("#frameOutput", value="remaining")
    page.click("#frameApply")
    page.click("#frameBack")
    assert run()["reading_c"] == 0

    # Move the active Japanese key to a different row while using English UI.
    page.select_option("#example", label="bilingual")
    assert run()["show_value"] == 42
    page.click("#lang")
    open_frame("sample")
    keys = page.locator("#caseFrame .key")
    keys.nth(0).fill("未使用")
    page.locator("#caseFrame .val").nth(1).fill("30")
    assert keys.nth(1).evaluate("""field => {
        field.focus()
        field.dispatchEvent(new CompositionEvent('compositionstart', {bubbles:true}))
        field.value = 'そくていかいし'
        field.dispatchEvent(new KeyboardEvent('keydown', {
            key:'Enter', isComposing:true, bubbles:true
        }))
        document.querySelector('#frameApply').click()
        if (!field.isConnected || job) return false
        field.value = '測定開始'
        field.dispatchEvent(new CompositionEvent('compositionend', {
            data:field.value, bubbles:true
        }))
        return field.isConnected
    }""")
    assert keys.nth(0).input_value() == "未使用"
    assert keys.nth(1).input_value() == "測定開始"
    page.click("#frameApply")
    page.wait_for_selector("#caseFrame", state="hidden")
    assert run()["show_value"] == 62
    assert not errors, errors
    browser.close()
    print("OK: For history, nested While, Sequence output, Case IME simulation")
