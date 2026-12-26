"""Preview enum arms by stable item ID in the offline parent diagram."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    card = page.locator('#nodes [data-id="branch"]')
    toggle = card.locator(".caseExpand")
    pick = card.locator(".caseSelect")
    key = card.locator(".caseKey")
    preview = card.locator(".casePreview")
    prev = card.locator(".casePrev")
    nxt = card.locator(".caseNext")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {
            "output": 42, "selected": {"type_id": "mode", "id": 2}
        }, page.inner_text("#report")

    def expand():
        if not pick.is_visible():
            toggle.click()
        pick.wait_for()

    def options():
        return pick.locator("option").evaluate_all("items => items.map(o => o.value)")

    def check(index, caption, value):
        assert pick.input_value() == str(index)
        assert key.text_content() == caption, key.text_content()
        assert caption in pick.locator("option:checked").text_content()
        assert json.loads(preview.text_content()) == value

    page.select_option("#example", label="enumeration")
    # Ensure the fixture exercises a fallback even when the example is exhaustive.
    page.evaluate("""() => {
        if (!Object.hasOwn(node('branch').op.enum_case, 'default')) {
            const doc = clone(project);
            doc.graph.nodes.find(n => n.id === 'branch').op.enum_case.default = -1;
            load(doc, 'with-fallback');
        }
    }""")
    fallback = page.evaluate("node('branch').op.enum_case.default")
    before = snapshot()
    run()
    expand()
    assert set(options()) == {"default", "0", "1"}
    pick.select_option(value="1")
    check(1, "#2 · 計測中", 42)
    page.dispatch_event("#search", "compositionstart")
    prev.click()
    nxt.click()
    pick.select_option(value="0")
    check(1, "#2 · 計測中", 42)
    page.dispatch_event("#search", "compositionend")
    nxt.click()
    assert pick.input_value() == "default"
    assert json.loads(preview.text_content()) == fallback
    nxt.click()
    assert pick.input_value() == "0"
    assert key.text_content().startswith("#0 · ")
    assert json.loads(preview.text_content()) == 0
    run()
    assert pick.input_value() == "0"
    prev.click()
    assert pick.input_value() == "default"
    prev.click()
    check(1, "#2 · 計測中", 42)
    page.click("#lang")
    check(1, "#2 · Measuring", 42)
    page.click("#lang")
    check(1, "#2 · 計測中", 42)
    toggle.click()
    assert not pick.is_visible()
    assert snapshot() == before

    # Move ID 2 to the first definition row without changing its numeric arm key.
    page.click('#nodes [data-id="mode"]')
    row = page.locator('#enumItems [data-item-id="2"]')
    row.locator('[data-field="ja"]').fill("収録中")
    row.locator('[data-field="en"]').fill("Recording")
    row.locator('[data-action="up"]').click()
    page.click("#panel .primary")
    expand()
    check(1, "#2 · 収録中", 42)
    page.click("#lang")
    check(1, "#2 · Recording", 42)
    run()
    pick.select_option(value="0")
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    doc = json.loads(data)
    nodes = {n["id"]: n for n in doc["graph"]["nodes"]}
    mode = nodes["mode"]["op"]["enum_select"]
    items = mode["definition"]["items"]
    assert [item["id"] for item in items] == [2, 0]
    assert (items[0]["ja"], items[0]["en"]) == ("収録中", "Recording")
    assert mode["selected"] == 2
    spec = nodes["branch"]["op"]["enum_case"]
    assert spec["arms"] == {"0": 0, "2": 42}
    page.set_input_files("#file", {"name": "reordered.onm", "mimeType": "application/json",
                                   "buffer": data})
    page.wait_for_function("!job && name === 'reordered'")
    expand()
    pick.select_option(value="1")
    check(1, "#2 · Recording", 42)
    run()

    # An exhaustive map with no fallback cycles between the two real arms.
    del spec["default"]
    page.evaluate("doc => load(doc, 'exhaustive')", doc)
    before = snapshot()
    expand()
    assert set(options()) == {"0", "1"}
    pick.select_option(value="1")
    nxt.click()
    assert pick.input_value() == "0"
    prev.click()
    check(1, "#2 · Recording", 42)
    run()
    assert snapshot() == before

    # Invalid draft arms retain their original ID and payload for inspection.
    spec["arms"]["77"] = 123
    page.evaluate("doc => load(doc, 'unresolved')", doc)
    before = snapshot()
    expand()
    pick.select_option(value="2")
    check(2, "#77 · Unresolved", 123)
    page.click("#lang")
    check(2, "#77 · 未解決", 123)
    assert snapshot() == before

    # A fallback alone is still a valid preview, even if its value is false.
    spec["arms"] = {}
    spec["default"] = False
    page.evaluate("doc => load(doc, 'fallback-only')", doc)
    before = snapshot()
    expand()
    assert options() == ["default"] and pick.input_value() == "default"
    assert prev.is_disabled() and nxt.is_disabled()
    assert json.loads(preview.text_content()) is False
    page.click("#lang")
    assert json.loads(preview.text_content()) is False
    assert snapshot() == before

    # A matching numeric ID must never borrow a caption from another type.
    del spec["default"]
    spec["arms"] = {"0": 0, "2": 42}
    spec["type_id"] = "other"
    page.evaluate("doc => load(doc, 'other-type')", doc)
    before = snapshot()
    expand()
    check(0, "#0 · Unresolved", 0)
    nxt.click()
    check(1, "#2 · Unresolved", 42)
    assert snapshot() == before

    # A duplicated definition ID invalidates just that ID, not its neighbor.
    spec["type_id"] = mode["definition"]["type_id"]
    items.append({"id": 2, "name": "別項目", "ja": "別項目", "en": "Other"})
    page.evaluate("doc => load(doc, 'duplicate-id')", doc)
    before = snapshot()
    expand()
    check(0, "#0 · Stop", 0)
    nxt.click()
    check(1, "#2 · Unresolved", 42)
    page.click("#lang")
    check(1, "#2 · 未解決", 42)
    assert snapshot() == before

    # Numeric arm keys are sparse and definition rows are in reverse order.
    # Neither the page index nor the definition index is an item ID.
    mode["definition"]["items"] = [
        {"id": i * 2, "name": f"項目{i}", "ja": f"項目{i}", "en": f"Item {i}"}
        for i in reversed(range(101))
    ]
    spec["arms"] = {str(i * 2): i + 41 for i in range(101)}
    page.evaluate("doc => load(doc, 'paged')", doc)
    before = snapshot()
    expand()
    assert options() == [str(i) for i in range(100)]
    check(0, "#0 · 項目0", 41)
    pick.press("PageDown")
    assert options() == ["100"]
    check(100, "#200 · 項目100", 141)
    page.click("#lang")
    check(100, "#200 · Item 100", 141)
    pick.press("PageUp")
    check(0, "#0 · Item 0", 41)
    prev.click()
    check(100, "#200 · Item 100", 141)
    nxt.click()
    check(0, "#0 · Item 0", 41)
    assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: enum preview by ID, fallback navigation, IME, bilingual rename and reload")
