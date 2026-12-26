"""Back from a branch must restore the exact preview, not the runtime selector."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def definition(version):
    # Make both axes scrollable. n2 is fully visible at the test offset.
    nodes = [{"id": "n0", "op": {"constant": version}}]
    nodes.extend({"id": f"extra{i}", "op": {"constant": 0}} for i in range(5))
    nodes.extend({"id": f"n{i}", "op": "add", "inputs": [f"n{i-1}", "extra0"]}
                 for i in range(1, 7))
    return {"id": "共通処理", "version": version, "output": "n6", "graph": {"nodes": nodes}}


# The Japanese key, literal "default", fallback and False all point to
# version 2. The wired selectors point to version 1 throughout.
one, two = ({"id": "共通処理", "version": v} for v in (1, 2))
keys = {"停止": one, **{f"条件{i:02d}": two for i in range(39)}, "測定開始": two, "default": two}
project = {"schema_version": 2, "layout": {}, "subgraphs": [definition(1), definition(2)],
           "graph": {"nodes": [
               {"id": "flag", "op": {"constant": True}},
               {"id": "key", "op": {"constant": "停止"}},
               {"id": "bool", "op": {"branch": {"when_true": one, "when_false": two}},
                "inputs": ["flag"]},
               {"id": "text", "op": {"text_branch": {"arms": keys, "default": two}},
                "inputs": ["key"]},
               {"id": "a", "op": "display", "inputs": ["bool"]},
               {"id": "b", "op": "display", "inputs": ["text"]},
           ]}}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    view = page.locator("#nodes .inlineBranchBody")
    choice = view.locator(".branchChoice")
    stage = view.locator(".branchStage")
    back = page.locator("#frameBack")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def viewport():
        return stage.evaluate("""s => {
            const r = s.getBoundingClientRect();
            const picker = s.parentElement.querySelector('.branchChoice');
            return [scale, dx, dy, r.x, r.y, s.scrollLeft, s.scrollTop,
                    picker.value, picker.selectedOptions[0].text, picker.options[0].value];
        }""")

    def visit(owner, index, caption, child):
        choice.select_option(value=str(index))
        stage.evaluate("s => s.scrollTo(149, 121)")
        previous = viewport()
        assert min(previous[5:7]) > 0 and caption in previous[8], previous
        target = view.locator('.branchBodyNode[data-body-id="n2"]' if child else ".branchOpen")
        page.dispatch_event("#search", "compositionstart")
        target.evaluate("b => b.click()")
        assert not back.count() and viewport() == previous and snapshot() == original
        page.dispatch_event("#search", "compositionend")
        target.click()
        expect(back).to_be_visible()
        assert page.evaluate("[current().id, current().version, frameTrail().length]") == ["共通処理", 2, 1]
        if child:
            assert page.evaluate("[...selected]") == ["n2"]
        page.click("#in")
        page.dispatch_event("#search", "compositionstart")
        back.evaluate("b => b.click()")
        expect(back).to_be_visible()
        page.dispatch_event("#search", "compositionend")
        back.click()
        expect(page.locator(f'#nodes [data-id="{owner}"] .branchExpand')).to_have_attribute("aria-expanded", "true")
        assert page.evaluate("[scope, frameTrail().length, [...selected]]") == [0, 0, [owner]]
        expect(target).to_be_focused()
        actual = viewport()
        assert actual == previous, (owner, previous, actual)
        assert snapshot() == original

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '分岐の復帰')", project)
        baseline = save()
        original = snapshot()
        for owner in ("text", "bool"):
            page.click(f'#nodes [data-id="{owner}"] .branchExpand')
            page.click("#out")
            area = page.locator("#canvas").bounding_box()
            page.mouse.move(area["x"] + 8, area["y"] + 8)
            page.mouse.down()
            page.mouse.move(area["x"] + 32, area["y"] + 27, steps=4)
            page.mouse.up()
            if owner == "text":
                view.locator(".branchNext").click()
                view.locator(".branchNext").click()
                visit(owner, 40, "測定開始", False)
                visit(owner, 41, '"default"', True)
                visit(owner, 42, "既定" if lang == "ja" else "Default", True)
            else:
                for child in (True, False):
                    visit(owner, 1, "偽" if lang == "ja" else "False", child)
        assert save() == baseline
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"a": 1, "b": 1}, page.inner_text("#report")
    assert not errors, errors
    browser.close()
print("OK: bilingual branch return, shared definitions, fallback, paging, scrolling, zoom, IME and save")
