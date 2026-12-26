"""Scenario 12.3: use a direct For count to turn 2 + 1 into [3, 4, 5]."""
import json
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

# No third constant for the count. The ID count1 is already in use.
fixture = {"schema_version": 2, "subgraphs": [], "layout": {}, "graph": {"nodes": [
    {"id": "count1", "op": {"constant": 2}, "label": "初期値 / Initial"},
    {"id": "one", "op": {"constant": 1}},
    {"id": "next", "op": "add", "inputs": ["count1", "one"], "label": "加算 / Add"},
    {"id": "out", "op": "display", "inputs": ["next"]},
]}}


def verify(doc, count):
    main = {n["id"]: n for n in doc["graph"]["nodes"]}
    assert len(main) == len(doc["graph"]["nodes"])
    loop = main["next"]
    source, state, step = loop["inputs"]
    assert (state, step) == ("count1", "one")
    assert main[state]["op"] == {"constant": 2} and main[step]["op"] == {"constant": 1}
    assert source not in {"next", "out", state, step}
    assert main[source]["op"] == {"constant": count}
    assert main["out"]["inputs"] == ["next"]
    body, = doc["subgraphs"]
    assert loop["op"]["for_loop"]["body"] == {"id": body["id"], "version": body["version"]}
    assert body["output"] == "next"
    assert next(n for n in body["graph"]["nodes"] if n["id"] == "next")["op"] == "add"
    assert source in doc["layout"]["onm3"]["main"]
    return source


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes .node[data-id="next"]')
    dialog = page.locator("#loopWrapDialog")
    direct = dialog.locator("#loopWrapDirect")
    count = dialog.locator("#loopWrapCount")
    value = dialog.locator("#loopWrapIterations")
    apply = dialog.locator("#loopWrapApply")

    def load(title, data):
        page.set_input_files("#file", {"name": title + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("title => !job && name === title", arg=title)

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, [...selected]])")

    def open_wrap():
        card.locator(".nodeTitle").click(button="right")
        page.click('#menu [data-action="wrap-for"]')
        page.select_option("#loopWrapState", value="count1")
        direct.check()
        expect(value).to_be_visible()
        expect(value).to_be_enabled()

    def create(n):
        value.fill("３" if lang == "ja" and n == 3 else str(n))
        apply.click()
        expect(dialog).to_be_hidden()
        wrapped = page.evaluate("project")
        source = verify(wrapped, n)
        assert len(wrapped["graph"]["nodes"]) == 5
        expect(page.locator(f'#wires path[data-source="{source}"][data-target="next"][data-index="0"]')).to_have_count(1)
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        return wrapped

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        load("加算-" + lang, json.dumps(fixture, ensure_ascii=False).encode("utf-8"))
        original = page.evaluate("project")
        open_wrap()
        labels.add(direct.evaluate("el => el.labels[0].textContent"))
        before = snapshot()
        for bad in ("", "-1", "1.5", "100001", "1e2", "測定"):
            value.fill(bad)
            apply.click()
            expect(value).to_have_attribute("aria-invalid", "true")
            expect(dialog.locator("#loopWrapError")).to_be_visible()
            assert snapshot() == before
        value.fill("3")
        value.dispatch_event("compositionstart")
        apply.click()
        page.keyboard.press("Escape")
        expect(dialog).to_be_visible()
        assert snapshot() == before
        value.dispatch_event("compositionend", {"data": "3"})
        page.click("#loopWrapCancel")
        expect(dialog).to_be_hidden()
        assert snapshot() == before

        # A stale direct count must not override the selected existing source.
        open_wrap()
        value.fill("7")
        direct.uncheck()
        count.select_option("one")
        apply.click()
        expect(dialog).to_be_hidden()
        assert page.evaluate("nodes().length === 4 && node('next').inputs[0] === 'one'")
        run({"out": 3})
        page.click("#undo")
        assert page.evaluate("project") == original

        for bound in (0, 100000):
            open_wrap()
            create(bound)
            if not bound:
                run({"out": 2})
            page.click("#undo")
            assert page.evaluate("project") == original

        open_wrap()
        wrapped = create(3)
        run({"out": 5})
        page.click("#undo")
        assert page.evaluate("project") == original
        run({"out": 3})
        page.click("#redo")
        assert page.evaluate("project") == wrapped
        card.locator(".nodeTitle").click(button="right")
        page.click('#menu [data-action="loop-history"]')
        history = page.evaluate("nodes().find(n => n.op === 'history' && n.inputs[0] === 'next').id")
        display = page.evaluate("id => nodes().find(n => n.op === 'display' && n.inputs[0] === id).id", history)
        expected = {"out": 5, display: [3, 4, 5]}
        run(expected)
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        verify(json.loads(data), 3)
        load("回数-" + lang, data)
        verify(page.evaluate("project"), 3)
        run(expected)

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en direct For count, existing source, invalid input, IME, cancel, bounds, undo, history and reload")
