"""TYP-009 through the offline editor."""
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

    page.select_option("#example", label="bytes")
    def expected(data):
        size = str(len(data))
        return {"bytes": {"bytes": data},
                "restored": {"shape": [size], "data": {"dtype": "u8", "values": list(map(str, data))}},
                "length": {"dtype": "u64", "value": size}}

    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected([0, 255, 0]), page.inner_text("#report")
        for data in [[], list(range(256))]:
            page.evaluate("""xs => change(() => {
                node("source").op.constant.values = xs.map(String);
                node("array").op.reshape.shape = [String(xs.length)];
            })""", data)
            assert run() == expected(data), page.inner_text("#report")
            if data:
                preview = page.evaluate("brief(result.outputs.bytes)")
                assert "256" in preview and len(preview) < 400
                for kind in ["tensor", "vector"]:
                    summary = page.evaluate("""kind => debugValue({
                        kind, dtype:"u8", length:256,
                        preview:[...result.outputs.bytes.bytes.slice(0,32), ...result.outputs.bytes.bytes.slice(-32)]
                    })""", kind)
                    assert "31,…,224" in summary and "u8" in summary
            page.click("#undo")
        assert run() == expected([0, 255, 0])
    assert not errors, errors
    browser.close()
print("OK: binary round trip, empty input, every byte and bounded preview")
