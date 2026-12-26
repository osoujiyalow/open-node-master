"""Scenario 12.3 from an empty canvas, using UI gestures and the offline runtime."""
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
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def place(kind, x, y):
        canvas = page.locator("#canvas").bounding_box()
        page.mouse.click(canvas["x"] + x * canvas["width"],
                         canvas["y"] + y * canvas["height"], button="right")
        page.click(f'#diagramPalette [data-palette-key="{kind}"]')
        return page.locator("#nodes .node.selected").get_attribute("data-id")

    def wire(source, target, index):
        card(source).locator(":scope > .pin.out").click()
        card(target).locator(f':scope > .pin[data-index="{index}"]').click()
        expect(page.locator(f'#wires path[data-source="{source}"][data-target="{target}"]'
                            f'[data-index="{index}"]')).to_have_count(1)

    def run(expected):
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")
        for key in expected:
            assert key in page.inner_text("#report")

    def corner(frame, control, left, bottom):
        expect(control).to_be_visible()
        rect = control.bounding_box()
        box = frame.bounding_box()
        scale = page.evaluate("scale")
        x = rect["x"] + rect["width"] / 2 - box["x"]
        y = rect["y"] + rect["height"] / 2 - box["y"]
        assert -2 <= (x if left else box["width"] - x) / scale <= 82, (rect, box)
        assert -2 <= (box["height"] - y if bottom else y) / scale <= 110, (rect, box)

    def wrap(kind):
        loop.locator(".nodeTitle").click(button="right")
        page.click(f'#menu [data-action="wrap-{kind}"]')
        page.select_option("#loopWrapState", value=initial)
        if kind == "for":
            page.check("#loopWrapDirect")
            page.fill("#loopWrapIterations", "３" if lang == "ja" else "3")
        else:
            # The comparison is the sole Boolean in the selection.
            expect(page.locator("#loopWrapStop")).to_have_value(done)
            page.fill("#loopWrapLimit", "４" if lang == "ja" else "4")
        page.click("#loopWrapApply")
        expect(page.locator("#loopWrapDialog")).to_be_hidden()
        expect(loop.locator(".loopDiagram")).to_be_visible()
        expect(loop.locator(".loopInitial")).to_contain_text("前回値" if lang == "ja" else "Previous")
        expect(loop.locator(".loopFinal")).to_contain_text("次回値" if lang == "ja" else "Next")
        corner(loop, loop.locator(".loopIterationButton"), True, True)

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", index=1)
        expect(page.locator("#nodes .node")).to_have_count(0)
        initial = place("constant", .16, .24)
        one = place("constant", .16, .66)
        add = place("add", .49, .37)
        out = place("display", .82, .24)
        loop = card(add)
        page.click("#front")
        for key, value in [(initial, "2"), (one, "1")]:
            page.fill(f'#dashboard [data-input="{key}"] input[type="number"]', value)
        page.click("#diagram")
        wire(initial, add, 0)
        wire(one, add, 1)
        wire(add, out, 0)
        run({out: 3})
        base = page.evaluate("project")

        wrap("for")
        count = loop.locator(".loopPinLabel").first
        expect(count).to_contain_text("N 回数" if lang == "ja" else "N Count")
        corner(loop, count, True, False)
        corner(loop, loop.locator(':scope > .pin[data-index="0"]'), True, False)
        loop.locator(".loopIterationButton").click()
        border = page.locator("#loopBorder")
        corner(border, border.locator('[data-role="count"]'), True, False)
        corner(border, border.locator('[data-role="index"]'), True, True)
        assert page.evaluate("node([...selected][0]).op.param.index") == 1
        page.click("#frameBack")
        expect(loop.locator(".loopDiagram")).to_be_visible()
        loop.locator(".loopHistoryButton").click()
        history = page.evaluate("""id => {
            const h = nodes().find(n => n.op === 'history' && n.inputs[0] === id);
            return nodes().find(n => n.op === 'display' && n.inputs[0] === h.id).id;
        }""", add)
        run({out: 5, history: [3, 4, 5]})

        # Return to precisely the same wired increment. Branch the result and
        # the original value into a comparison: 3 > 2 is true on the first pass.
        page.click("#undo")
        page.click("#undo")
        assert page.evaluate("project") == base
        done = place("greater", .82, .73)
        wire(add, done, 0)
        wire(initial, done, 1)
        loop.click()
        card(done).click(modifiers=["Shift"])
        wrap("while")
        stop = loop.locator(".loopStopButton")
        corner(loop, stop, False, True)
        expect(stop).to_contain_text("真で停止" if lang == "ja" else "Stop if true")
        stop.click()
        corner(border, border.locator('[data-role="index"]'), True, True)
        corner(border, border.locator('[data-role="stop"]'), False, True)
        expect(page.locator("#frameStop")).to_be_focused()
        expect(page.locator("#frameStop")).to_have_value(done)
        expect(page.locator("#frameMax")).to_have_value("4")
        page.click("#frameBack")
        # Seed = 2, step = +1. Zero iterations would produce 2, two would produce 4.
        run({out: 3})
        print(f"OK {lang}: blank canvas, wired 2 + 1, For [3, 4, 5], While 3 > 2 stops after one")

    assert not errors, errors
    browser.close()
