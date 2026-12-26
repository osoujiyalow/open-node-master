"""Draw a text branch around an addition and verify exact UTF-8 keys in both UIs."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML
example = DEFAULT_HTML.parents[1] / "docs/audit/phase11hv/start.onm"
fixture = json.loads(example.read_text(encoding="utf-8"))
fixture["graph"]["nodes"].append({"id": "selector", "op": {"constant": "測定開始"}})
fixture["layout"]["onm3"]["main"]["selector"] = {"x": 300, "y": 0}


def check_branch(doc):
    nodes = {n["id"]: n for n in doc["graph"]["nodes"]}
    assert set(nodes) == {"selector", "seed", "next", "out"}
    assert nodes["next"]["label"] == "次の値 / Next"
    assert nodes["selector"]["op"] == {"constant": "測定開始"}
    assert nodes["next"]["inputs"] == ["selector", "seed"]
    assert nodes["out"]["inputs"] == ["next"]
    spec = nodes["next"]["op"]["text_branch"]
    assert list(spec["arms"]) == ["測定開始"]
    assert spec["arms"]["測定開始"] != spec["default"]
    return spec


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept() if d.type == "confirm" else d.dismiss())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    dialog = page.locator("#branchWrapDialog")
    key = dialog.locator("#branchWrapKey")
    apply = dialog.locator("#branchWrapApply")

    def card(identifier):
        return page.locator(f'#nodes .node[data-id="{identifier}"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, [...selected].sort()])")

    def run(value, button="#run"):
        page.click(button)
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": value}, page.inner_text("#report")

    def draw(mode):
        a, b = card("one").bounding_box(), card("next").bounding_box()
        start = (a["x"] - 15, min(a["y"], b["y"]) - 15)
        end = (b["x"] + b["width"] + 15, max(n["y"] + n["height"] for n in (a, b)) + 15)
        if lang == "en":
            start, end = end, start
        page.mouse.click(*start, button="right")
        page.click('#diagramPalette [data-draw-loop="branch"]')
        expect(page.locator("#canvas")).to_have_attribute("data-draw-loop", "branch")
        page.mouse.move(*start)
        page.mouse.down()
        page.mouse.move(*end, steps=8)
        assert sorted(page.locator(".marqueeHit").evaluate_all("a => a.map(b => b.dataset.id)")) == ["next", "one"]
        if mode == "escape":
            page.keyboard.press("Escape")
        page.mouse.up()
        expect(page.locator("#canvas[data-draw-loop], #selectionMarquee, .marqueeHit")).to_have_count(0)
        if mode != "escape":
            expect(dialog).to_be_visible()
            dialog.locator("#branchWrapSelector").select_option(value="selector")
            dialog.locator("#branchWrapFallback").select_option(value="seed")
            before = snapshot()
            key.fill("")
            key.focus()
            reading = "そくていかいし"
            cdp.send("Input.imeSetComposition", {
                "text": reading, "selectionStart": len(reading), "selectionEnd": len(reading),
            })
            assert page.evaluate("composing") and key.input_value() == reading
            # Do not move focus or accidentally commit the conversion by pressing the button.
            apply.evaluate("b => b.click()")
            expect(dialog).to_be_visible()
            assert snapshot() == before
            cdp.send("Input.insertText", {"text": "測定開始"})
            expect(key).to_have_value("測定開始")
            if mode == "cancel":
                dialog.locator("#branchWrapCancel").click()
            else:
                apply.click()
        expect(dialog).to_be_hidden()

    for lang, other in (("ja", "en"), ("en", "ja")):
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '文字列分岐 / Text branch')", fixture)
        page.click("#out")
        run(3)
        card("one").locator(".nodeTitle").click()
        before = snapshot()
        for mode in ("escape", "cancel"):
            draw(mode)
            assert snapshot() == before

        draw("apply")
        assert page.evaluate("[scope, undo.length, redo.length, dirty]") == [0, 1, 0, True]
        wrapped = page.evaluate("project")
        spec = check_branch(wrapped)
        toggle = card("next").locator(".branchExpand")
        if toggle.get_attribute("aria-expanded") != "true":
            toggle.click()
        preview = card("next").locator(".branchChoice")
        before = snapshot()
        preview.select_option(index=1)
        preview.select_option(index=0)
        expect(preview.locator("option:checked")).to_contain_text("測定開始")
        assert snapshot() == before
        run(3)
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert check_branch(json.loads(data.decode("utf-8"))) == spec
        page.click("#undo")
        assert page.evaluate("project") == fixture
        assert page.evaluate("[undo.length, redo.length]") == [0, 1]
        page.click("#redo")
        assert page.evaluate("project") == wrapped

        # Reload under the other display language and exercise the actual wired selector.
        page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", other)
        name = "文字列分岐-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json", "buffer": data})
        page.wait_for_function("n => name === n && !job", arg=name)
        assert check_branch(page.evaluate("project")) == spec
        run(3)
        page.click("#front")
        field = page.locator('#dashboard [data-input="selector"] textarea')
        expect(field).to_have_value("測定開始")
        field.fill("停止")
        run(2, "#dashRun")
        assert page.evaluate("node('selector').op.constant") == "停止"
        field.fill("測定開始")
        run(3, "#dashRun")
        page.click("#diagram")

    assert not errors, errors
    browser.close()
    print("OK: ja/en text branch drawing, IME, cancellation, identity, undo, cross-language reload and fallback")
