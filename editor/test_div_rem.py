"""NUM-006 to NUM-009 through the offline editor."""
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

    def i8(value):
        return {"dtype": "i8", "value": str(value)}

    # Exercise the fallback without relying on the installed Chromium version.
    assert page.evaluate("""() => {
        const raw = Object.getOwnPropertyDescriptor(JSON, "rawJSON");
        try {
            Object.defineProperty(JSON, "rawJSON", {value: undefined, configurable: true});
            const input = {"~onm0~": ["~onm1~", -0, 0, "負のゼロ"]};
            const copy = JSON.parse(str(input, null, 2))["~onm0~"];
            return copy[0] === "~onm1~" && Object.is(copy[1], -0)
                && Object.is(copy[2], 0) && copy[3] === "負のゼロ";
        } finally {
            if (raw) Object.defineProperty(JSON, "rawJSON", raw);
            else delete JSON.rawJSON;
        }
    }""")
    page.select_option("#example", label="div_rem")
    expected = {"quotient": i8(-2), "remainder": i8(-1), "negated": i8(7),
                "magnitude": i8(7), "inverse": -0.25}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        page.click('[data-id="remainder_port"]')
        assert page.input_value("#numericPortId") == "remainder"
        page.click('[data-id="divide"]')
        assert page.input_value("#divRemRounding") == "toward_zero"
        page.select_option("#divRemRounding", value="floor")
        page.click("#panel .primary")
        assert run() == dict(expected, quotient=i8(-3), remainder=i8(2))
        page.click("#undo")
        for edit in ['node("b").op.constant.value = "0"', 'node("x").op.constant = 0']:
            page.evaluate("() => change(() => { " + edit + "; })")
            assert run() is None
            assert "DIV_ZERO" in page.inner_text("#report.error")
            page.click("#undo")
            assert run() == expected
    # A plain f64 constant must keep the sign bit through the worker and disk.
    page.evaluate("""() => change(() => {
        node("x").op.constant = -0;
        node("reciprocal").op = "negate";
        node("absolute").inputs = ["x"];
    })""")
    assert run() is not None
    assert page.evaluate("Object.is(result.outputs.inverse, 0) && Object.is(result.outputs.magnitude, 0)")
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    page.select_option("#example", label="bilingual")
    page.set_input_files("#file", {"name": "符号.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '符号'")
    assert page.evaluate('Object.is(node("x").op.constant, -0)')
    assert run() is not None
    assert page.evaluate("Object.is(result.outputs.inverse, 0)")
    page.evaluate('() => change(() => { node("x").op.constant = 0; })')
    assert run() is not None
    assert page.evaluate("Object.is(result.outputs.inverse, -0)")
    page.click("#undo")
    assert page.evaluate('Object.is(node("x").op.constant, -0)')
    assert not errors, errors
    browser.close()
print("OK: integer quotient and remainder, unary operations, zero division and undo")
