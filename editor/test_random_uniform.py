"""NUM-021 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML



with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda dialog: dialog.accept("検索") if dialog.type == "prompt" else dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="random_uniform")
    state = {"method": "splitmix64", "version": 1, "state": "11400714819323198485"}
    expected = {"sample": 0.8833108082136426, "next_state": state, "direct": 0.43152799704850997,
                "resumed": 0.43152799704850997, "same": True}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="state_port"]')
        assert page.input_value("#rngPortId") == "state"
        page.click('[data-id="saved"]')
        assert page.input_value("#rngStateValue") == state["state"]
        page.fill("#rngStateValue", "0")
        page.click("#panel .primary")
        assert run() == dict(expected, resumed=expected["sample"], same=False)
        page.click("#undo")
        assert run() == expected
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    page.select_option("#example", label="bilingual")
    page.set_input_files("#file", {"name": "再開.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '再開'")
    assert run() == expected
    for language in ["en", "ja"]:
        if language == "ja":
            page.click("#lang")
        page.evaluate("""() => change(() => { node("saved").op.rng_state.version = 2; })""")
        page.click('[data-id="saved"]')
        assert "2" in page.inner_text("#rngStateIdentity")
        assert not page.is_checked("#rngStateReplace")
        assert page.evaluate('node("saved").op.rng_state.version') == 2
        page.check("#rngStateReplace")
        page.fill("#rngStateValue", state["state"])
        page.click("#panel .primary")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: state port, deterministic restart, undo and UTF-8 round trip")
