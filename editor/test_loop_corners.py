"""Check For / While corner controls, pin geometry and iteration navigation offline."""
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

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    original = page.evaluate("project")
    loop = page.locator('#nodes .node[data-id="loop"]')
    iteration = page.locator(".inlineLoop > .loopIterationButton")
    stop = loop.locator(".loopStopButton")
    stop_target = loop.locator('.innerTerminal[data-role="stop"]')
    count_pin = loop.locator(':scope > .pin[data-index="0"]')
    labels = set()

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo])")

    def load(doc):
        page.evaluate("doc => load(doc, '枠の配置')", doc)
        expect(iteration).to_have_count(0)
        loop.locator(".loopExpand").click()

    def corner(control, left, bottom):
        # Compare the rendered centers in diagram units, independent of the zoom.
        expect(control).to_be_visible()
        box, frame = control.bounding_box(), loop.bounding_box()
        scale = page.evaluate("scale")
        x = box["x"] + box["width"] / 2 - frame["x"]
        y = box["y"] + box["height"] / 2 - frame["y"]
        assert -1 <= (x if left else frame["width"] - x) / scale <= 82, box
        assert 0 <= (frame["height"] - y if bottom else y) / scale <= 110, box
        return y / scale

    def corners():
        corner(iteration, True, True)
        corner(stop, False, is_while)
        if is_while:
            expect(loop.locator(".loopPinLabel").first).not_to_contain_text("N ")
            return
        assert abs(corner(count_pin, True, False) - 57) < 1.5
        n = loop.locator(".loopPinLabel").first
        expect(n).to_contain_text("N Count" if language == "en" else "N 回数")
        assert abs(corner(n, True, False) - 57) < 2
        edge = page.locator('#wires path[data-source="count"][data-target="loop"][data-index="0"]')
        assert edge.evaluate("""(wire, pin) => {
            const end = wire.getPointAtLength(wire.getTotalLength()).matrixTransform(wire.getScreenCTM());
            const r = pin.getBoundingClientRect();
            return r.left <= end.x && end.x <= r.right && r.top <= end.y && end.y <= r.bottom;
        }""", count_pin.element_handle())
        corner(loop.locator(".loopHistoryButton"), False, True)
        corner(loop.locator(".loopCollectButton"), False, True)

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", language)
        for is_while in (False, True):
            doc = deepcopy(original)
            body = doc["subgraphs"][0]["graph"]["nodes"]
            # Use a different ID and list position. Only param.index=1 is the index terminal.
            index = body.pop(1)
            index["id"] = "反復"
            body.append(index)
            if is_while:
                graph = doc["graph"]
                graph["nodes"] = [n for n in graph["nodes"] if n["id"] in ("seed", "loop", "final")]
                owner = next(n for n in graph["nodes"] if n["id"] == "loop")
                owner["op"] = {"while_loop": {"body": {"id": "step", "version": 1}, "max_iterations": 5}}
                owner["inputs"] = ["seed"]
            load(doc)
            before = snapshot()
            corners()
            labels.add(iteration.get_attribute("aria-label") or iteration.get_attribute("title"))
            page.click("#out")
            corners()
            loop.locator('.innerOutput[data-body-id="done"]').click()
            corner(stop_target, False, is_while)
            page.keyboard.press("Escape")
            expect(stop_target).to_be_hidden()

            loop.locator(":scope > .pin.out").click()
            expect(iteration).to_be_disabled()
            # The two existing inlet targets must still be reachable while wiring.
            for selector in [".loopInlet"] + ([] if is_while else [".loopIndexInlet"]):
                inlet = loop.locator(selector).bounding_box()
                button = iteration.bounding_box()
                assert inlet["y"] + inlet["height"] <= button["y"]
            iteration.evaluate("b => b.click()")
            assert page.evaluate("scope === 0 && wire === 'loop'")
            page.keyboard.press("Escape")
            expect(iteration).to_be_enabled()
            # Delete on the iteration shortcut must not edit the parent selection.
            page.click('#nodes .node[data-id="seed"]')
            iteration.press("Delete")
            assert snapshot() == before
            assert page.evaluate("[...selected]") == ["seed"]
            expect(iteration).to_be_focused()
            page.dispatch_event("#search", "compositionstart")
            iteration.evaluate("b => b.click()")
            page.dispatch_event("#search", "compositionend")
            assert page.evaluate("scope === 0 && !wire")
            assert snapshot() == before
            if language == "ja":
                iteration.click()
            else:
                iteration.press("Enter")
            assert page.evaluate("[current().id, [...selected]]") == ["step", ["反復"]]
            expect(page.locator('#nodes .node.selected[data-id="反復"]')).to_be_visible()
            page.click("#frameBack")
            assert snapshot() == before
            page.click("#run")
            page.wait_for_function("!job")
            expected = {"final": 5}
            if not is_while:
                expected.update(completed=3, history=[3, 4, 5])
            assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

            # A dense body scrolls independently of the iteration control.
            body.extend({"id": f"extra{i}", "op": {"constant": i}} for i in range(10))
            load(doc)
            position = iteration.bounding_box()
            assert loop.locator(".loopDiagram").evaluate("d => {d.scrollTop = d.scrollHeight; return d.scrollTop > 0}")
            assert iteration.bounding_box() == position
            body.remove(index)
            load(doc)
            expect(iteration).to_be_hidden()
            expect(stop).to_be_visible()

    assert None not in labels and len(labels) >= 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en loop corners, count wire alignment, scrolling, iteration navigation, guards and execution")
