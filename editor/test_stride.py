"""ARR-018 through the offline editor."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML


def tensor(values, shape=None):
    return {"shape": shape or [str(len(values))], "data": {"dtype": "u8", "values": list(values)}}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="stride")
    expected = {"sampled": tensor("024"), "ch0": tensor("024"), "ch1": tensor("13")}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="channels"]')
        page.fill("#tensorChannelCount", "3")
        page.click("#panel .primary")
        assert run() == dict(expected, ch0=tensor("03"), ch1=tensor("14"))
        page.click('[data-id="ch1_port"]')
        page.select_option("#tensorPortId", value="ch2")
        page.click("#panel .primary")
        assert run() == dict(expected, ch0=tensor("03"), ch1=tensor("2"))
        page.click("#undo")
        page.click("#undo")
        assert run() == expected
        page.evaluate("""() => change(() => { node("step").op.constant.value = "0"; })""")
        assert run() is None
        assert "STEP_ZERO" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: stride, channel count, secondary port selection and undo in both languages")
