"""LOG-010 to LOG-013 through the offline editor."""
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

    page.select_option("#example", label="logic")
    expected = {"bool_and_out": False, "bool_or_out": True, "bool_xor_out": True,
                "bool_not_out": False, "bit_and_out": {"dtype": "u8", "value": "12"},
                "bit_xor_out": {"dtype": "u8", "value": "165"},
                "bit_not_out": {"dtype": "u8", "value": "254"}}
    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected, page.inner_text("#report")
        for output in expected:
            name = output.removesuffix("_out")
            pins = page.locator(f'[data-id="{name}"] button.pin')
            ports = pins.evaluate_all("items => items.map(x => x.dataset.port).sort()")
            assert ports == (["a", "out"] if name.endswith("_not") else ["a", "b", "out"])
            inferred = page.evaluate("id => typeOf(current(), id)", name)
            assert inferred == ("bool" if name.startswith("bool") else {"scalar": "u8"})
        page.evaluate("""() => change(() => { node("b").op.constant = true; })""")
        assert run() == dict(expected, bool_and_out=True, bool_xor_out=False)
        page.click("#undo")
        for edit in ['node("a").op.constant = 1', 'node("mask").op.constant.dtype = "u16"']:
            page.evaluate("() => change(() => { " + edit + "; })")
            assert run() is None
            assert page.locator("#report.error").count()
            page.click("#undo")
            assert run() == expected
    assert not errors, errors
    browser.close()
print("OK: boolean and fixed-width bit operations, type errors and undo in both languages")
