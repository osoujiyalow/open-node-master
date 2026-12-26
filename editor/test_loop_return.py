"""Reopen the exact expanded loop and viewport after viewing its body offline."""
from copy import deepcopy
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


def fixture(template, kind):
    doc = deepcopy(template)
    loop = next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")
    target = {"id": "step", "version": 2}
    if kind == "for":
        loop["op"]["for_loop"]["body"] = target
    else:
        loop["op"] = {"while_loop": {"body": target, "max_iterations": 5}}
        loop["inputs"] = ["seed"]
        doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"] if n["id"] in ("seed", "loop", "final")]
    # Keep version 1 first. A long dependency chain and tall column force both scrollbars.
    body = deepcopy(doc["subgraphs"][0])
    body["version"] = 2
    previous = "one"
    for i in range(12):
        name = f"補正{i}"
        body["graph"]["nodes"].extend([
            {"id": f"extra{i}", "op": {"constant": i}},
            {"id": name, "op": "add", "inputs": [previous, "one"]},
        ])
        previous = name
    doc["subgraphs"].append(body)
    return doc


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    template = page.evaluate("project")
    card = page.locator('#nodes .node[data-id="loop"]')
    expand = card.locator(".loopExpand")
    diagram = card.locator(".loopDiagram")
    back = page.locator("#frameBack")

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty])")

    def viewport():
        return diagram.evaluate("""view => {
            const r = view.getBoundingClientRect();
            return [scale, dx, dy, r.x, r.y, r.width, r.height, view.scrollLeft, view.scrollTop];
        }""")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind in ("for", "while"):
            page.evaluate("doc => load(doc, '反復')", fixture(template, kind))
            saved = save()
            before = snapshot()
            expand.click()
            page.click("#out")
            area = page.locator("#canvas").bounding_box()
            page.mouse.move(area["x"] + 8, area["y"] + 8)
            page.mouse.down()
            page.mouse.move(area["x"] + 32, area["y"] + 27, steps=4)
            page.mouse.up()
            diagram.evaluate("view => view.scrollTo(39, 82)")
            original = viewport()
            assert all(x > 0 for x in original[-2:]), original
            for selector, child in ((".loopIterationButton", "i"),
                                    ('.loopBodyNode[data-body-id="next"]', "next"),
                                    (".loopStopButton", None)):
                card.locator(selector).click()
                expect(back).to_be_visible()
                assert page.evaluate("[current().id, current().version, frameTrail().length]") == ["step", 2, 1]
                if child:
                    assert page.evaluate("[...selected]") == [child]
                else:
                    expect(page.locator("#frameStop")).to_be_focused()
                page.click("#in")
                page.dispatch_event("#search", "compositionstart")
                back.evaluate("b => b.click()")
                expect(back).to_be_visible()
                page.dispatch_event("#search", "compositionend")
                back.click()
                expect(expand).to_have_attribute("aria-expanded", "true")
                expect(diagram).to_be_visible()
                assert page.evaluate("[scope, frameTrail().length, [...selected]]") == [0, 0, ["loop"]]
                actual = viewport()
                assert actual == original, (selector, original, actual)
                assert snapshot() == before
            assert save() == saved
            page.click("#run")
            page.wait_for_function("!job")
            assert page.evaluate("result?.outputs.final") == 5, page.inner_text("#report")
            assert snapshot() == before

    assert not errors, errors
    browser.close()
    print("OK: ja/en expanded For and While return, version, canvas, scroll, selection, IME and save")
