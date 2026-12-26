"""DBG-010: overlay observed counts per wire without inventing unobserved zeros."""
import re
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def body(version):
    return {"id": "計測", "version": version, "output": "double", "graph": {"nodes": [
        {"id": "x", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "double", "op": "add", "inputs": ["x", "x"]},
    ]}}


call = {"call": {"id": "計測", "version": 1}}
project = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 12345}},
        {"id": "order", "op": {"constant": 5}},
        {"id": "first", "op": call, "inputs": ["seed"], "after": ["order"]},
        {"id": "second", "op": call, "inputs": ["first"]},
        {"id": "out", "op": "display", "inputs": ["second"]},
    ]},
    "subgraphs": [body(1), body(2)],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("doc => load(doc, '通過回数')", project)
    marked = page.locator("#wires path[data-transfers]")
    order = page.locator("#wires path.order")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def debug(action, state):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("[dbg.error, dbg.at]")
        assert snapshot() == before

    def wire(source, target, index):
        return page.locator(f'#wires path[data-source="{source}"][data-target="{target}"]'
                            f'[data-index="{index}"]')

    def unobserved():
        expect(marked).to_have_count(0)
        expect(page.locator("#wires path[data-transfers='0']")).to_have_count(0)

    def verify(path, count):
        expect(path).to_have_attribute("data-transfers", str(count))
        title = path.locator("title")
        expect(title).to_have_count(1)
        assert title.evaluate("e => e.namespaceURI") == "http://www.w3.org/2000/svg"
        text = title.text_content()
        assert str(count) in text and "12345" not in text, text
        return text

    def repeated(count):
        expect(marked).to_have_count(2)
        titles = [verify(wire("x", "double", i), count) for i in range(2)]
        for i, text in enumerate(titles):
            assert re.search(rf"(?:入力|Input)\s*{i+1}\b", text), text
            assert re.search(rf"(?:通過回数|Transfers)\s*{count}\b", text), text
            pin = page.locator(f'#nodes [data-id="double"] > .pin[data-index="{i}"]')
            assert pin.get_attribute("title").count(text) == 1
        return titles

    before = snapshot()
    expect(order).to_have_count(1)
    unobserved()
    page.select_option("#where", index=1)
    for i in range(2):
        expect(wire("x", "double", i)).to_have_count(1)
    page.click('#nodes [data-id="double"]')
    page.keyboard.press("F9")
    page.select_option("#where", index=0)
    debug("Start", "paused")
    unobserved()
    debug("Continue", "paused")
    assert page.evaluate("dbg.at.id") == "double"
    first_frame = page.evaluate("dbg.at.frame")
    repeated(1)
    debug("Continue", "paused")
    assert page.evaluate("dbg.at.frame") != first_frame
    japanese = repeated(2)
    assert all(re.search(r"[ぁ-んァ-ン一-龯]", text) for text in japanese), japanese
    page.click("#lang")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    english = repeated(2)
    assert all(re.search(r"[A-Za-z]", text) for text in english) and english != japanese
    assert page.evaluate("dbg.state") == "paused"
    debug("Continue", "done")
    assert page.evaluate("result.outputs") == {"out": 49380}
    page.select_option("#where", index=0)
    expect(marked).to_have_count(3)
    expect(order).to_have_count(1)
    assert order.get_attribute("data-transfers") is None
    for source, target in [("seed", "first"), ("first", "second"), ("second", "out")]:
        verify(wire(source, target, 0), 1)

    page.click('#nodes [data-id="seed"] .out')
    page.mouse.move(590, 370)
    expect(page.locator("#wires path.preview")).to_have_count(1)
    expect(marked).to_have_count(3)
    page.keyboard.press("Escape")

    # The other version has identical local IDs but was never invoked.
    page.select_option("#where", index=2)
    expect(wire("x", "double", 0)).to_have_count(1)
    unobserved()
    page.select_option("#where", index=1)
    assert repeated(2) == english
    page.click("#lang")
    assert repeated(2) == japanese
    assert snapshot() == before

    # A fresh run must drop previous counts before executing its first input.
    page.select_option("#where", index=0)
    debug("Start", "paused")
    unobserved()
    debug("Continue", "paused")
    repeated(1)
    debug("Stop", "stopped")
    page.evaluate("doc => load(doc, '再読込')", project)
    unobserved()
    page.select_option("#where", index=1)
    unobserved()
    assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: ja/en SVG wire counts by graph version and input slot, order excluded, fresh run")
