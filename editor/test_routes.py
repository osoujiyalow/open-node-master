"""ED-018. Route repeated inputs independently in the bundled offline editor."""
from pathlib import Path
import json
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
        {"id": "差", "op": "subtract", "inputs": ["a", "a"]},
        {"id": "result", "op": "display", "inputs": ["差"]},
    ]},
    "subgraphs": [],
    "layout": {},
}
route = {'["a","差",0]': [{"x": 1, "y": 2}, {"x": 3, "y": 4}]}
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept("内部") if d.type == "prompt" else d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("p => load(p,'ED-018')", fixture)
    card = page.locator('#nodes [data-id="差"]')
    first = page.locator('#wires [data-target="差"][data-input-index="0"]')
    second = page.locator('#wires [data-target="差"][data-input-index="1"]')
    dialog = page.locator("#wireRoute")
    rows = dialog.locator("li")

    def edit():
        card.click()
        page.click('#panel [data-route-index="0"]')

    def add(x, y):
        page.click("#routeAdd")
        rows.last.locator('[data-role="X"]').fill(str(x))
        rows.last.locator('[data-role="Y"]').fill(str(y))

    def check_routed():
        assert page.evaluate("project.layout.wireRoutes") == {"main": route}
        assert "L1 2 L3 4 L" in first.get_attribute("d")
        assert "L" in second.get_attribute("d") and "C" not in second.get_attribute("d")
        assert page.evaluate('node("差").inputs') == ["a", "a"]

    edit()
    assert dialog.locator("h2").inner_text() == "配線経路を編集"
    add(3, 4)
    add(1, "1e999")
    page.click("#routeApply")
    assert "有限" in dialog.locator('[role="alert"]').inner_text()
    assert page.evaluate("project") == fixture
    rows.last.locator('[data-role="Y"]').fill("2")
    rows.last.locator(".up").click()
    rows.first.locator("input").first.dispatch_event("compositionstart")
    page.click("#routeApply")
    assert page.evaluate("!dirty && !undo.length")
    rows.first.locator("input").first.dispatch_event("compositionend")
    page.click("#routeApply")
    check_routed()
    page.click("#undo")
    assert page.evaluate("project") == fixture
    page.click("#redo")
    check_routed()
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs") == {"result": 0}

    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    assert json.loads(data)["layout"]["wireRoutes"] == {"main": route}
    page.set_input_files("#file", {"name": "経路.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && !undo.length")
    check_routed()

    page.click("#lang")
    card.locator('.pin[data-index="0"]').click(button="right")
    page.click('#menu [data-action="route"]')
    assert dialog.locator("h2").inner_text() == "Edit wire route"
    rows.first.locator(".remove").click()
    page.click("#routeCancel")
    check_routed()
    edit()
    page.click("#routeReset")
    page.click("#routeApply")
    assert "L" in first.get_attribute("d") and "C" not in first.get_attribute("d")
    assert page.evaluate("!project.layout.wireRoutes && undo.length === 1")
    page.click("#undo")
    check_routed()
    page.evaluate('connect(node("差"),0,"b")')
    page.evaluate('connect(node("差"),0,"a")')
    assert page.evaluate("!project.layout.wireRoutes")
    assert "L" in first.get_attribute("d") and "C" not in first.get_attribute("d")
    page.click("#undo")
    page.click("#undo")
    check_routed()
    card.click()
    page.locator('#nodes [data-id="a"]').click(modifiers=["Shift"])
    card.click(button="right")
    page.click('#menu [data-action="duplicate"]')
    assert page.evaluate("project.layout.wireRoutes.main") == {
        **route, '["a_copy","差_copy",0]': [{"x": 37, "y": 38}, {"x": 39, "y": 40}],
    }
    page.click("#undo")
    check_routed()
    page.evaluate('() => { selected = new Set(["a","差"]); extract(); }')
    key = page.evaluate("JSON.stringify(ref(project.subgraphs[0]))")
    assert page.evaluate("project.layout.wireRoutes") == {key: route}
    page.evaluate("go(1)")
    assert "L1 2 L3 4 L" in first.get_attribute("d")
    page.click("#undo")
    check_routed()
    assert not errors, errors
    browser.close()
print("OK: ordered wire routes, finite coordinates, IME, undo, save, bilingual menu, rewiring")
