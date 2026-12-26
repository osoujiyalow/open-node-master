"""Scenario 12.4 from an empty canvas, using UI gestures and the offline runtime."""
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
    prompts = []

    def answer(dialog):
        if dialog.type == "prompt":
            prompts.append(dialog.message)
            dialog.accept(part)
        else:
            dialog.accept()

    page.on("dialog", answer)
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

    def action(target, kind):
        target.click(button="right")
        page.click(f'#menu [data-action="{kind}"]')

    def command(name, state="paused"):
        page.click("#debug" + name)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("[dbg.state,dbg.error,dbg.at]")
        expect(page.locator("#watch-state")).to_have_attribute("data-state", state)
        return page.evaluate("dbg.at")

    def check_inputs():
        inputs = page.locator("#watch-inputs [data-index]")
        expect(inputs.locator("code")).to_have_text(["40", "2"])
        for i in range(2):
            prefix = "入力 " if lang == "ja" else "In "
            expect(inputs.nth(i)).to_have_attribute("data-index", str(i))
            expect(inputs.nth(i).locator("span")).to_have_text(prefix + str(i + 1))
            assert inputs.nth(i).get_attribute("aria-description").endswith(" " + str(i))

    def snapshot():
        return page.evaluate("str([project, name, dirty, undo, redo])")

    for lang, part in (("ja", "測定値の加算"), ("en", "Sum")):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.select_option("#example", index=1)
        expect(page.locator("#nodes .node")).to_have_count(0)
        left = place("constant", .16, .24)
        right = place("constant", .16, .66)
        add = place("add", .49, .37)
        display = place("display", .82, .37)
        page.click("#front")
        for key, value in [(left, "40"), (right, "2")]:
            page.fill(f'#dashboard [data-input="{key}"] input[type="number"]', value)
        page.click("#diagram")
        wire(left, add, 0)
        wire(right, add, 1)
        wire(add, display, 0)
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {display: 42}
        action(card(add), "extract")
        assert prompts[-1] == ("部品名" if lang == "ja" else "Subgraph name")
        before = snapshot()
        definition = {"id": part, "version": 1}
        assert page.evaluate("id => node(id).op.call", add) == definition
        assert page.evaluate("id => node(id).inputs", add) == [left, right]

        # Confirm the source and public port ID separately for both operands.
        required = "必須" if lang == "ja" else "Required"
        for index, source in enumerate((left, right)):
            pin = card(add).locator(f':scope > .pin[data-index="{index}"]')
            port = f"arg{index + 1}"
            expect(pin).to_have_attribute("data-port", port)
            expect(pin).to_have_attribute("data-required", "true")
            title = pin.get_attribute("aria-label")
            assert all(token in title for token in (source, port, required)), title
            assert title.count(source) == 1, title
        output = card(add).locator(":scope > .pin.out")
        expect(output).to_have_attribute("data-port", add)
        action(output, "port-help")
        info = page.locator("#portHelpText")
        expect(info).to_contain_text(add, timeout=15000)
        help_text = info.text_content()
        assert part in help_text and help_text.count(required) == 2, help_text
        assert help_text.index("arg1") < help_text.index("arg2") < help_text.index(add)
        page.keyboard.press("Escape")
        expect(page.locator("#portHelpDialog")).to_have_count(0)
        card(add).dblclick()
        expect(page.locator("#frameBar.callFrame small")).to_contain_text(part + " @1")
        for index, arg in enumerate(("arg1", "arg2")):
            expect(page.locator(f'#wires path[data-source="{arg}"][data-target="{add}"]'
                                f'[data-index="{index}"]')).to_have_count(1)
        # The original addition and the new call share a local ID. A child
        # breakpoint must not implicitly target the call site.
        action(card(add), "breakpoint")
        action(card(add).locator(':scope > .pin[data-index="0"]'), "probe")
        expect(card(add).locator(".breakBadge")).to_be_visible()
        expect(card("arg1").locator(".probeBadge")).to_be_visible()
        page.click("#frameBack")
        expect(card(add)).to_be_focused()
        expect(card(add).locator(".breakBadge")).to_have_count(0)
        assert page.evaluate("[scope, [...selected]]") == [0, [add]]
        action(card(add), "breakpoint")
        # Probe the actual output wire, even if the debugger refitted the canvas.
        path = page.locator(f'#wires path[data-source="{add}"][data-target="{display}"]')
        point = path.evaluate("""edge => {
            const p = edge.getPointAtLength(edge.getTotalLength()/2).matrixTransform(edge.getScreenCTM());
            return [p.x, p.y];
        }""")
        page.mouse.click(*point, button="right")
        page.click('#menu [data-action="probe"]')
        expect(card(add).locator(".probeBadge")).to_be_visible()
        assert snapshot() == before

        assert command("Start")["id"] in (left, right)
        caller = command("Continue")
        assert caller["id"] == add and caller["depth"] == 0 and caller["inputs"] == [40, 2]
        check_inputs()
        child = command("Continue")
        assert child["id"] == add and child["graph"] == definition and child["depth"] == 1
        assert child["inputs"] == [40, 2]
        check_inputs()
        expect(page.locator("#nodes .debugCurrent")).to_have_attribute("data-id", add)
        expect(card("arg1").locator(".probePreview")).to_have_text("40")
        expect(page.locator('#watch-probes [data-node="arg1"] .watch-value')).to_have_text("40")
        watch = page.locator(f'#watch-probes [data-node="{add}"] .watch-value')
        expect(watch).to_have_text("未実行" if lang == "ja" else "Pending")
        next_node = command("Out")
        assert next_node["depth"] == 0 and next_node["id"] == display
        expect(card(add).locator(".probePreview")).to_have_text("42")
        expect(watch).to_have_text("42")
        command("Continue", "done")
        assert page.evaluate("result?.outputs") == {display: 42}
        assert snapshot() == before
        print(f"OK {lang}: blank graph, extract, inspect pins, return, scoped stops, probes 40 and 42")

    assert len(prompts) == 2 and not errors, (prompts, errors)
    browser.close()
