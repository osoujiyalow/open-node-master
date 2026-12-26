"""Restore the exact occurrence, page and viewport of an expanded sequence."""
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

# The same definition appears on all three pages, even in cleanup. No ID-only
# lookup can distinguish these occurrences. Version 1 is a deliberate decoy.
ref = {"id": "計測", "version": 2}
project = {
    "schema_version": 2,
    "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 17}},
        {"id": "run", "op": {"sequence": {
            "steps": [ref] * 228, "cleanup": ref,
        }}, "inputs": ["seed"]},
        {"id": "result", "op": "display", "inputs": ["run"]},
    ]},
    "subgraphs": [
        {"id": "計測", "version": version, "output": "value",
         "graph": {"nodes": [
             {"id": "value", "op": {"param": {"index": 0, "ty": "number"}}},
         ]}}
        for version in (1, 2)
    ],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="run"]')
    expand = card.locator(".sequenceExpand")
    diagram = card.locator(".inlineSequenceBody")
    back = page.locator("#frameBack")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def viewport():
        return diagram.evaluate("""view => {
            const r = view.getBoundingClientRect();
            return [scale, dx, dy, r.x, r.y, view.scrollLeft, view.scrollTop,
                    ...Array.from(view.querySelectorAll('.sequenceStep'), b => b.dataset.step)];
        }""")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def visit(key, first):
        target = diagram.locator(f'.sequenceStep[data-step="{key}"]')
        # Leave the target off-centre. Restoring the page and centring it
        # without restoring the original scroll offset would fail this check.
        target.evaluate("""b => {
            const view = b.closest(".inlineSequenceBody");
            view.scrollLeft = b.offsetLeft - 71;
        }""")
        original = viewport()
        assert original[5] > 0 and original[7] == first, original
        target.click()
        expect(back).to_be_visible()
        assert page.evaluate("[current().id, current().version, frameTrail().length]") == ["計測", 2, 1]
        expect(page.locator("#frameBar [aria-current]")).to_have_attribute("data-step", key)
        page.click("#in")
        page.dispatch_event("#search", "compositionstart")
        back.evaluate("b => b.click()")
        expect(back).to_be_visible()
        page.dispatch_event("#search", "compositionend")
        back.click()
        expect(expand).to_have_attribute("aria-expanded", "true")
        expect(target).to_be_focused()
        assert page.evaluate("[scope, frameTrail().length, [...selected]]") == [0, 0, ["run"]]
        actual = viewport()
        assert actual == original, (key, original, actual)
        assert snapshot() == before

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '順次復帰')", project)
        saved = save()
        before = snapshot()
        expand.click()
        fitted = page.evaluate("scale")
        page.click("#out")
        assert page.evaluate("scale") != fitted
        area = page.locator("#canvas").bounding_box()
        page.mouse.move(area["x"] + 8, area["y"] + 8)
        page.mouse.down()
        page.mouse.move(area["x"] + 32, area["y"] + 27, steps=4)
        page.mouse.up()
        visit("17", "0")
        card.locator(".sequenceNext").click()
        visit("117", "100")
        visit("168", "100")
        card.locator(".sequenceNext").click()
        visit("217", "200")
        visit("cleanup", "200")
        card.locator(".sequencePrev").click()
        visit("132", "100")
        # Follow a different occurrence if the user switches tabs inside.
        diagram.locator('.sequenceStep[data-step="132"]').click()
        page.locator('#frameBar [data-step="201"]').click()
        back.click()
        expect(diagram.locator('.sequenceStep[data-step="201"]')).to_be_focused()
        assert viewport()[7] == "200" and snapshot() == before
        # Move the active step across a page boundary.
        diagram.locator('.sequenceStep[data-step="200"]').click()
        page.click("#stepLeft")
        back.click()
        expect(diagram.locator('.sequenceStep[data-step="199"]')).to_be_focused()
        assert viewport()[7] == "100"
        page.click("#undo")
        if back.is_visible():
            back.click()
        assert page.evaluate("project") == project
        assert save() == saved
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.result") == 17, page.inner_text("#report")
    assert not errors, errors
    browser.close()
print("OK: bilingual sequence return, repeated steps, cleanup, paging, focus, scroll, zoom, IME and save")
