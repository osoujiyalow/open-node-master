"""NUM-010 to NUM-017 through the offline editor."""
import math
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
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    page.select_option("#example", label="real_math")
    expected = {"power_out": 8, "log_out": 3, "sqrt_out": math.sqrt(2), "ln_out": 0,
                "exp_out": math.e, "sin_out": math.sqrt(0.5), "cos_out": math.sqrt(0.5),
                "tan_out": 1, "inverse_out": math.pi / 2}

    def verify(**changes):
        outputs = run()
        assert outputs and outputs.keys() == expected.keys(), page.inner_text("#report")
        for key, value in dict(expected, **changes).items():
            assert math.isclose(outputs[key], value, rel_tol=0, abs_tol=1e-15), (key, outputs[key])

    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        verify()
        page.click('[data-id="log"] .pin[data-index="1"]', button="right")
        page.click('#menu [data-action="disconnect"]')
        verify(log_out=math.log(8))
        page.click("#undo")
        page.click('[data-id="log"]')
        page.click("#disconnectLogBase")
        verify(log_out=math.log(8))
        page.click("#undo")
        page.click('[data-id="inverse"]')
        page.select_option("#inverseTrigFunction", value="acos")
        page.click("#panel .primary")
        verify(inverse_out=0)
        page.click("#undo")
        page.evaluate("""() => change(() => { node("one").op.constant = 1.0001; })""")
        assert run() is None
        assert "DOMAIN" in page.inner_text("#report.error")
        page.click("#undo")
        verify()
    assert not errors, errors
    browser.close()
print("OK: logarithm base disconnect, inverse trig domain and undo in both languages")
