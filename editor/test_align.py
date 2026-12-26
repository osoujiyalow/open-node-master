"""ED-017. Align actual diagram nodes via both controls in offline Chromium."""
from copy import deepcopy
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)

fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "a", "op": {"constant": 6}},
        {"id": "b", "op": {"constant": 2}},
        {"id": "差", "op": "subtract", "inputs": ["a", "b"]},
        {"id": "result", "op": "display", "inputs": ["差"]},
    ]},
    "subgraphs": [],
    "layout": {"onm3": {"main": {
        "a": {"x": 12, "y": 0, "note": "保持"},
        "b": {"x": 30, "y": 145},
        "差": {"x": 5, "y": 290},
        "result": {"x": -250, "y": 145},
    }}},
}
expected = deepcopy(fixture)
for key in ("a", "b", "差"):
    expected["layout"]["onm3"]["main"][key]["x"] = 5

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def history():
        return page.evaluate("[undo.length, redo.length, dirty]")

    def card(node):
        return page.locator(f'#nodes [data-id="{node}"]')

    action = '[data-action="align-left"]'
    inspector = page.locator("#panel " + action)
    menu = page.locator("#menu " + action)
    for lang, caption in [("ja", "左揃え"), ("en", "Align left")]:
        if lang == "en":
            page.click("#lang")
        page.evaluate("p => load(p, 'ED-017')", fixture)
        page.evaluate("alignLeft()")
        assert not inspector.count() and history() == [0, 0, False]
        card("a").click()
        page.evaluate("alignLeft()")
        assert not inspector.count() and history() == [0, 0, False]
        card("b").click(modifiers=["Shift"])
        card("差").click(modifiers=["Shift"])
        assert inspector.inner_text() == caption
        # A click while composition is active must not commit a layout change.
        page.dispatch_event("#search", "compositionstart")
        inspector.evaluate("b => b.click()")
        page.dispatch_event("#search", "compositionend")
        assert page.evaluate("project") == fixture and history() == [0, 0, False]
        card("a").click(button="right")
        assert menu.inner_text() == caption
        (menu if lang == "ja" else inspector).click()
        assert page.evaluate("project") == expected and history() == [1, 0, True]
        inspector.click()
        assert history() == [1, 0, True]
        page.click("#undo")
        assert page.evaluate("project") == fixture and history() == [0, 1, True]
        page.click("#redo")
        assert page.evaluate("project") == expected and history() == [1, 0, True]
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result.outputs") == {"result": 4}
        card("a").click()
        page.evaluate("remove()")
        remaining = page.evaluate("project.layout.onm3.main")
        assert remaining == {k: v for k, v in expected["layout"]["onm3"]["main"].items() if k != "a"}
        page.click("#undo")
        assert page.evaluate("project") == expected
    assert not errors, errors
    browser.close()
print("OK: align left, selection boundaries, bilingual actions, IME, undo/redo, wiring")
