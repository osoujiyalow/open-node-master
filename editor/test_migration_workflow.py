"""Scenario 12.2: exercise the workflow, not user familiarity or visual acceptance."""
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

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    panel = page.locator("#dashboard")
    nodes = page.locator("#nodes .node")
    wires = page.locator("#wires path.wireIssue")
    pins = page.locator('#nodes .pin[aria-invalid="true"]')
    text = "測定開始 / Start 🧪 か\u3099 が"

    def place(kind):
        area = panel.locator(".dash-body.freePanel")
        box = area.bounding_box()
        x = 336 if kind == "display" else 32
        y = 32 + 224 * (panel.locator(".dash-card" if kind == "display" else ".dash-field").count())
        page.mouse.click(box["x"] + x, box["y"] + y, button="right")
        page.click(f'#panelPalette [data-panel-key="{kind}"]')
        attr = "data-output" if kind == "display" else "data-input"
        return panel.locator(f'[{attr}]').last.get_attribute(attr)

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def connect(source, target, index=0):
        card(source).locator(":scope > .pin.out").click()
        card(target).locator(f':scope > .pin[data-index="{index}"]').click()
        expect(page.locator(f'#wires path[data-source="{source}"][data-target="{target}"]'
                            f'[data-index="{index}"]')).to_have_count(1)

    def run_panel():
        page.click("#split")
        page.click("#dashRun")
        page.wait_for_function("!job")
        expect(panel).to_be_visible()
        expect(page.locator("#canvas")).to_be_visible()
        for target in (first, second):
            expect(panel.locator(f'[data-output="{target}"] output')).to_have_text("42")
        assert panel.locator(f'[data-output="{message}"] output').text_content() == text

    for language in ("ja", "en"):
        expect(page.locator("html")).to_have_attribute("lang", language)
        page.click("#diagram")
        page.select_option("#example", index=1)
        expect(nodes).to_have_count(0)
        page.click("#front")
        left, right, note = place("number"), place("number"), place("text")
        first, second, message = place("display"), place("display"), place("display")
        for key, value in [(left, "40"), (right, "2")]:
            panel.locator(f'[data-input="{key}"] input[type="number"]').fill(value)
        command = panel.locator(f'[data-input="{note}"] textarea')
        command.dispatch_event("compositionstart")
        command.fill(text)
        command.dispatch_event("compositionend", {"data": text})
        page.click("#diagram")
        expect(nodes).to_have_count(6)
        page.click("#fit")

        # Place Add in the open space between the input and indicator columns.
        a, b = card(left).bounding_box(), card(second).bounding_box()
        page.mouse.click((a["x"] + a["width"] + b["x"]) / 2,
                         (a["y"] + b["y"] + b["height"]) / 2, button="right")
        page.fill("#diagramSearch", "加算" if language == "ja" else "Add")
        page.click('#diagramPalette [data-palette-key="add"]')
        expect(nodes).to_have_count(7)
        adder = nodes.last.get_attribute("data-id")
        connect(left, adder)
        connect(right, adder, 1)
        connect(adder, first)
        connect(adder, second)
        connect(note, message)
        branch = page.locator(f'#wires circle.wireJunction[data-source="{adder}"]')
        expect(branch).to_have_count(1)

        # Replace only the second operand with the UTF-8 control, then repair it.
        connect(note, adder, 1)
        page.click("#check")
        page.wait_for_function("!job")
        expect(page.locator("#report")).to_contain_text("TYPE")
        expect(wires).to_have_count(1)
        expect(wires).to_have_attribute("data-source", note)
        expect(wires).to_have_attribute("data-target", adder)
        expect(wires).to_have_attribute("data-index", "1")
        expect(wires.locator("title")).to_contain_text("入力 2" if language == "ja" else "Input 2")
        expect(pins).to_have_count(1)
        expect(card(adder).locator('.pin[data-index="1"]')).to_have_attribute("aria-invalid", "true")
        connect(right, adder, 1)
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        expect(wires).to_have_count(0)
        expect(pins).to_have_count(0)
        run_panel()
        expect(branch).to_have_count(1)

        # Open the saved ONM document in the opposite language and repeat the run.
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        document = json.loads(data.decode("utf-8"))
        graph = {n["id"]: n for n in document["graph"]["nodes"]}
        assert graph[note]["op"]["constant"] == text
        assert graph[adder]["inputs"] == [left, right]
        assert graph[first]["inputs"] == graph[second]["inputs"] == [adder]
        page.click("#diagram")
        page.click("#lang")
        page.select_option("#example", index=1)
        expect(nodes).to_have_count(0)
        page.set_input_files("#file", {"name": "測定.onm", "mimeType": "application/json", "buffer": data})
        expect(nodes).to_have_count(7)
        expect(branch).to_have_count(1)
        run_panel()
        expect(command).to_have_value(text)
    assert not errors, errors
    browser.close()
    print("OK: scenario 12.2, ja/en controls, fan-out, type error repair, execution and UTF-8 reload")
