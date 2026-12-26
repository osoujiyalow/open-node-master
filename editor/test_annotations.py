"""ED-019. Offline editor annotations, synthetic IME events and WASI isolation."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

bundle = (Path(sys.argv[1]) if len(sys.argv) > 1 else
          DEFAULT_HTML)
fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "value", "op": {"constant": 1}},
        {"id": "output", "op": "display", "inputs": ["value"]},
    ]},
    "subgraphs": [{"id": "測定", "version": 1, "output": "n",
                   "graph": {"nodes": [{"id": "n", "op": {"constant": 0}}]}}],
    "layout": {"other": {"keep": 42}},
}
text = "  <A> 測定\n何か & 😀  "

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(bundle.read_text(encoding="utf-8"), timeout=60000)

    def add(label):
        page.click("#canvas", position={"x": 45, "y": 35}, button="right")
        action = page.locator('#menu [data-action="add-annotation"]')
        assert label in action.inner_text()
        action.click()
        page.wait_for_selector("#annotationText")

    def drag(dx, dy):
        box = page.locator(".annotation-handle").bounding_box()
        x, y = box["x"] + 10, box["y"] + 10
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x + dx, y + dy, steps=5)
        page.mouse.up()

    def notes():
        return page.evaluate("annotationItems()")

    page.evaluate("p => load(p, 'ED-019')", fixture)
    add("注釈を追加")
    page.fill("#annotationText", "  \n")
    page.click("#annotationApply")
    assert page.inner_text(".annotation-error")
    page.fill("#annotationText", text)
    page.dispatch_event("#annotationText", "compositionstart")
    page.locator("#annotationApply").evaluate("b => b.click()")
    assert page.is_visible("#annotationText")
    page.dispatch_event("#annotationText", "compositionend")
    page.click("#annotationCancel")
    assert page.evaluate("[undo.length, dirty, project]") == [0, False, fixture]
    add("注釈を追加")
    page.fill("#annotationText", text)
    page.click("#annotationApply")
    assert page.text_content(".annotation-body") == text
    assert not page.locator(".annotation-body *").count()
    before = notes()
    scale = page.evaluate("scale")
    drag(-100, 10)
    assert notes() == before
    drag(60, 50)
    after = notes()
    for axis, delta in [("x", 60), ("y", 50)]:
        assert abs(after[0][axis] - before[0][axis] - delta / scale) < 1
    assert page.evaluate("undo.length") == 2
    page.click("#undo")
    assert notes() == before
    page.click("#redo")
    assert notes() == after
    page.click("#lang")
    page.click(".annotation button")
    assert page.inner_text("#annotationHeading") == "Edit annotation"
    page.fill("#annotationText", text + "A")
    page.click("#annotationApply")
    assert notes() == [{**after[0], "text": text + "A"}]
    page.evaluate("go(1)")
    assert notes() == []
    add("Add annotation")
    page.fill("#annotationText", "部品")
    page.click("#annotationApply")
    sub = notes()
    page.evaluate("go(0)")
    assert page.text_content(".annotation-body") == text + "A"
    page.click(".annotation button")
    page.click("#annotationDelete")
    assert not notes()
    page.click("#undo")
    main = notes()
    assert main == [{**after[0], "text": text + "A"}]
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    project = json.loads(data)
    assert project["layout"]["annotations"]["main"] == main
    assert project["layout"]["other"] == {"keep": 42}
    assert page.evaluate("project.graph") == fixture["graph"]
    assert sorted(n["id"] for n in project["graph"]["nodes"]) == ["output", "value"]
    page.set_input_files("#file", {"name": "注釈.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '注釈'")
    assert notes() == main
    assert page.evaluate("[undo.length, dirty]") == [0, False]
    page.evaluate("go(1)")
    assert notes() == sub
    page.evaluate("go(0)")
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result?.outputs") == {"output": 1}, page.inner_text("#report")
    assert page.evaluate("result.trace.length") == 2
    assert not errors, errors
    browser.close()
    print("ED-019 annotations OK")
