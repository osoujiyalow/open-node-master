"""TYP-006 through the offline editor."""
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

    page.select_option("#example", label="fixed_point")
    # String.prototype.fixed must not make primitive tags look like fixed-point types.
    assert page.evaluate("""() =>
        ["number", "text", "array", "bool"].every(ty => !isFixedType(ty)) &&
        isFixedType(typeOf(current(), "fixed"))""")
    expected = {"signed": {"dtype": "i8", "fraction_bits": 2, "raw": "-5", "decimal": "-1.25"},
                "unsigned": {"dtype": "u8", "fraction_bits": 2, "raw": "255", "decimal": "63.75"}}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="fixed"]')
        page.fill("#fixedFractionBits", "0")
        page.click("#panel .primary")
        assert run()["signed"] == dict(expected["signed"], fraction_bits=0, decimal="-5")
        page.click("#undo")
        page.evaluate("""() => change(() => {
            node("raw_u").op.constant = {dtype:"u64",value:"18446744073709551615"};
            node("fixed_u").op.fixed_point.fraction_bits = 63;
        })""")
        value = run()["unsigned"]
        assert value["decimal"] == "1." + str(10**63 - 5**63)
        assert value["decimal"] in page.evaluate("brief(result.outputs.unsigned)")
        page.click("#undo")
        page.evaluate("""() => change(() => { node("fixed").op.fixed_point.fraction_bits = 8; })""")
        assert run() is None
        assert "FIXED_BITS" in page.inner_text("#report.error")
        page.click("#undo")
        assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: fixed-point precision, fraction width checks and undo in both languages")
