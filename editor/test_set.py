"""TYP-016 through the offline editor."""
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

    page.select_option("#example", label="set")
    def expected(values):
        items = sorted(set(values))
        return {"set": {"set": {"dtype": "i32", "values": list(map(str, items))}},
                "size": {"dtype": "u64", "value": str(len(items))},
                **{f"has{i}": i in items for i in (1, 2, 3)}}

    for language in ["ja", "en"]:
        if language == "en":
            page.click("#lang")
        assert run() == expected([2, 1, 2]), page.inner_text("#report")
        for data in [[], [-1, 3, 3, 10, 2], list(range(255, -1, -1))]:
            page.evaluate("""xs => change(() => {
                node("source").op.constant.values = xs.map(String);
                node("array").op.reshape.shape = [String(xs.length)];
            })""", data)
            assert run() == expected(data), page.inner_text("#report")
            if len(data) > 16:
                preview = page.evaluate("brief(result.outputs.set)")
                assert "256" in preview and len(preview) < 240
            page.click("#undo")
        assert run() == expected([2, 1, 2])
        page.evaluate("""() => change(() => {
            const a = node("array");
            a.op = {bool_tensor:{shape:["3"], values:[true,true,true]}};
            a.inputs = [];
            for (const id of ["one","two","three"]) node(id).op.constant = id !== "two";
        })""")
        assert run() == {"set": {"bool_set": [True]}, "size": {"dtype":"u64", "value":"1"},
                         "has1": True, "has2": False, "has3": True}
        page.click("#undo")
        page.evaluate("""() => change(() => {
            node("source").op.constant = {dtype:"u64", values:[
                "18446744073709551615", "18446744073709551614", "18446744073709551615"]};
            for (const id of ["one","two","three"]) node(id).op.constant.dtype = "u64";
            node("one").op.constant.value = "18446744073709551615";
        })""")
        out = run()
        assert out["has1"] and not out["has2"] and not out["has3"]
        assert out["set"]["set"]["values"] == [str(2**64 - 2), str(2**64 - 1)]
        assert str(2**64 - 1) in page.evaluate("brief(result.outputs.set)")
        page.click("#undo")
    assert not errors, errors
    browser.close()
print("OK: integer set membership, uniqueness, order, empty set and bounded display")
