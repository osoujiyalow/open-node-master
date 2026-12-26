"""Inspect loop bodies from the parent diagram without changing the saved project."""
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
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def snapshot():
        return page.evaluate("[str(project), str(project.layout), dirty, undo.length, redo.length]")

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.locator("#report.error").count(), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def inspect_loop(owner, body, child, inputs, result_id, expected):
        parent = page.locator(f'#nodes [data-id="{owner}"]')
        toggle = parent.locator("button.loopExpand")
        diagram = page.locator(".inlineLoop .loopDiagram")
        item = diagram.locator(f'.loopBodyNode[data-body-id="{child}"]')
        before = snapshot()
        context = page.evaluate("[scope, frameTrail().length]")
        assert run()[result_id] == expected
        assert toggle.get_attribute("aria-expanded") == "false"
        toggle.click()
        assert toggle.get_attribute("aria-expanded") == "true"
        item.wait_for(state="visible")
        assert page.evaluate("[scope, frameTrail().length]") == context
        assert snapshot() == before

        # The expanded drawing must leave the real parent terminals accessible.
        for index in range(inputs):
            parent.locator(f'.pin[data-index="{index}"]').click()
        parent.locator(".pin.out").click()
        assert page.evaluate("wire") == owner
        page.keyboard.press("Escape")
        assert page.evaluate("wire") is None
        assert item.is_visible()
        assert snapshot() == before

        language = page.locator("html").get_attribute("lang")
        caption = [toggle.inner_text(), toggle.get_attribute("title"), diagram.inner_text()]
        page.click("#lang")
        assert page.locator("html").get_attribute("lang") != language
        assert item.is_visible()
        assert caption != [toggle.inner_text(), toggle.get_attribute("title"), diagram.inner_text()]
        assert run()[result_id] == expected
        assert item.is_visible()
        assert snapshot() == before

        toggle.click()
        assert toggle.get_attribute("aria-expanded") == "false"
        assert not diagram.is_visible()
        assert snapshot() == before
        toggle.click()
        item.click()
        page.wait_for_selector("#frameApply")
        assert page.evaluate("current().id") == body
        assert page.evaluate("[...selected]") == [child]
        assert page.locator(f'#nodes .selected[data-id="{child}"]').is_visible()
        assert page.locator(".loopFrame").is_visible()
        assert run()[result_id] == expected
        assert snapshot() == before

        page.click("#frameBack")
        assert page.evaluate("[scope, frameTrail().length]") == context
        assert parent.is_visible()
        assert snapshot() == before

    page.select_option("#example", label="energy")
    inspect_loop("integral", "accumulate", "increment", 4, "history_j", [5, 11, 18, 24])

    page.select_option("#example", label="warmup")
    page.dblclick('#nodes [data-id="run"]')
    page.wait_for_selector("#frameApply")
    assert page.evaluate("current().id") == "heat"
    inspect_loop("settled", "approach", "done", 3, "reading_c", [27.5, 0.5])
    page.click("#frameBack")
    assert page.evaluate("scope") == 0
    assert run()["reading_c"] == [27.5, 0.5]
    # Expanding shifts the displayed downstream cards. A drag should store
    # only the requested delta in the original, unexpanded coordinate space.
    page.select_option("#example", label="energy")
    page.click('[data-id="integral"] .loopExpand')
    # A context click on a child must not offer deletion of the parent.
    page.locator('.loopBodyNode[data-body-id="increment"]').click(button="right")
    assert page.locator("#menu").is_hidden()
    page.click("#innerWireCancel")
    page.click('[data-id="initial"] .out')
    page.click('[data-id="integral"] .pin[data-index="0"]')
    assert run()["history_j"] == []
    page.click("#undo")
    assert run()["history_j"] == [5, 11, 18, 24]
    page.click('[data-id="integral"] .loopExpand')
    key = "energy_j"
    old = page.evaluate("id => positions().get(id)", key)
    layout = page.evaluate("project.layout.onm3?.main || {}")
    scale = page.evaluate("scale")
    card = page.locator('[data-id="energy_j"]').bounding_box()
    x, y = card["x"] + 12, card["y"] + 12
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 10, y + 10, steps=5)
    page.mouse.up()
    after = page.evaluate("project.layout.onm3.main")
    assert abs(after[key]["x"] - old["x"] - 10 / scale) < 2
    assert abs(after[key]["y"] - old["y"] - 10 / scale) < 2
    assert {k:v for k,v in after.items() if k != key} == {k:v for k,v in layout.items() if k != key}
    page.click("#undo")
    assert page.evaluate("project.layout.onm3?.main || {}") == layout
    # Dropping a palette node over the body should add it to the correct scope.
    page.click('[data-id="integral"] .loopExpand')
    page.fill("#search", "constant")
    parent_count = page.evaluate("nodes().length")
    page.locator("#palette button").first.drag_to(page.locator(".loopDiagram"))
    assert page.evaluate("[scope, expandedLoop?.id]") == [0, "integral"]
    assert page.evaluate("project.graph.nodes.length") == parent_count
    has_constant = 'defs().find(d => d.id === "accumulate").graph.nodes.some(n => n.id === "constant1")'
    assert page.evaluate(has_constant)
    page.click("#undo")
    assert not page.evaluate(has_constant)
    assert not errors, errors
    browser.close()
    print("OK: bilingual inline For and While, parent wiring, focused editing and view-only layout")
