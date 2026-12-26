"""Connect a body output directly to a For collection terminal in the parent view."""
from copy import deepcopy
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def nodes(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    original = page.evaluate("project")
    original["subgraphs"][0]["graph"]["nodes"].append(
        {"id": "sample", "op": "add", "inputs": ["i", "one"]})
    loop = page.locator('#nodes [data-id="loop"]')
    fallback = loop.locator(".loopCollectButton")
    terminal = loop.locator('.innerTerminal[data-role="collect"]')
    dialog = page.locator("#collectionDialog")
    value = dialog.locator("#collectionValue")
    every = dialog.locator("#collectionAll")
    accept = dialog.locator("#collectionAccept")
    apply = dialog.locator("#collectionApply")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail()])")

    def expand():
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()

    def load(doc):
        page.evaluate("doc => load(doc, 'ループ内の収集')", doc)
        expand()
        expect(terminal).not_to_be_visible()

    def source(name):
        return loop.locator(f'.innerOutput[data-body-id="{name}"]')

    def choose(name):
        expand()
        pin = source(name)
        if pin.get_attribute("aria-pressed") != "true":
            pin.click()
        expect(terminal).to_be_visible()
        expect(terminal).to_be_enabled()

    def open_dialog(name):
        before = snapshot()
        choose(name)
        terminal.click()
        expect(dialog).to_be_visible()
        expect(value).to_have_value(name)
        assert page.evaluate("scope") == 0
        assert snapshot() == before

    def submit(name):
        apply.click()
        expect(dialog).not_to_be_visible()
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        after = page.evaluate("project")
        display, = page.evaluate("[...selected]")
        main = nodes(after)
        assert main[display]["op"] == "display"
        collector = main[main[display]["inputs"][0]]
        assert collector["inputs"] == ["loop"]
        assert collector["op"]["collect"]["value"] == name
        assert main["loop"]["inputs"] == nodes(original)["loop"]["inputs"]
        body = after["subgraphs"][0]
        assert body["output"] == "next" and body["stop"] == "done"
        assert name in body["exports"]
        return display, after

    def run(extra):
        page.click("#run")
        page.wait_for_function("!job")
        expected = {"final": 5, "history": [3, 4, 5], "completed": 3, **extra}
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    captions = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        load(original)
        before = snapshot()
        for excluded in ("state", "done"):
            source(excluded).click()
            expect(terminal).not_to_be_visible()
            expect(fallback).to_be_visible()
            source(excluded).click()
        choose("sample")
        expect(fallback).not_to_be_visible()
        captions.add((terminal.inner_text(), terminal.get_attribute("title")))
        page.dispatch_event("#search", "compositionstart")
        terminal.click()
        expect(dialog).not_to_be_visible()
        page.dispatch_event("#search", "compositionend")
        assert snapshot() == before
        open_dialog("sample")
        every.check()
        dialog.locator("#collectionCancel").click()
        expect(dialog).not_to_be_visible()
        expect(fallback).to_be_visible()
        assert snapshot() == before

        # Drag with pointer capture, then cancel without changing the graph.
        pin = source("sample")
        pin.scroll_into_view_if_needed()
        box = pin.bounding_box()
        x, y = box["x"] + box["width"]/2, box["y"] + box["height"]/2
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x + 8, y)
        expect(terminal).to_be_visible()
        target = terminal.bounding_box()
        page.mouse.move(target["x"] + target["width"]/2,
                        target["y"] + target["height"]/2, steps=6)
        page.mouse.up()
        expect(dialog).to_be_visible()
        expect(value).to_have_value("sample")
        dialog.locator("#collectionCancel").click()
        expect(dialog).not_to_be_visible()
        assert snapshot() == before

        # The one-based iteration number includes the early-stop iteration.
        open_dialog("sample")
        every.check()
        expect(accept).to_be_disabled()
        value.dispatch_event("compositionstart")
        apply.click()
        expect(dialog).to_be_visible()
        value.dispatch_event("compositionend")
        assert snapshot() == before
        display, added = submit("sample")
        run({display: [1, 2, 3]})
        page.click("#undo")
        assert page.evaluate("project") == original
        run({})
        page.click("#redo")
        assert page.evaluate("project") == added
        run({display: [1, 2, 3]})

        load(original)
        open_dialog("sample")
        expect(every).not_to_be_checked()
        accept.select_option("done")
        position, _ = submit("sample")
        run({position: [3]})
        page.click("#undo")
        assert page.evaluate("project") == original

        # While keeps its ordinary Next and Stop controls, but no For collector.
        doc = deepcopy(original)
        owner = nodes(doc)["loop"]
        body = owner["op"]["for_loop"]["body"]
        owner["op"] = {"while_loop": {"body": body, "max_iterations": 5}}
        owner["inputs"] = ["seed"]
        doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                 if n["id"] in ("seed", "loop", "final")]
        load(doc)
        before = snapshot()
        source("sample").click()
        expect(loop.locator('.innerTerminal[data-role="output"]')).to_be_visible()
        expect(terminal).not_to_be_visible()
        assert snapshot() == before

        shared = deepcopy(original)
        shared["graph"]["nodes"].append({**nodes(shared)["loop"], "id": "second"})
        load(shared)
        expect(source("sample")).not_to_be_visible()
        expect(terminal).not_to_be_visible()

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en in-frame collection, condition/all, early exit, IME, cancel, undo and guards")
