"""Navigate by stable terminal ID between the main diagram and its front panel."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    panel = page.locator("#dashboard")
    inputs = panel.locator('[role="tab"][data-page="inputs"]')
    outputs = panel.locator('[role="tab"][data-page="outputs"]')
    control = panel.locator('[data-input="amplitude"]')
    amplitude = control.locator('input[type="number"]')
    pulses = panel.locator('[data-input="pulses"] textarea')
    indicator = panel.locator('[data-output="waveform_v"]')
    locate = page.locator('#menu [data-action="locate-panel"]')

    def snapshot():
        return page.evaluate("str([project, name, undo, redo, dirty, result?.outputs])")

    def card(key):
        return page.locator(f'#nodes .node[data-id="{key}"]')

    def menu(key):
        page.click("#fit")
        card(key).locator(".nodeTitle").click(button="right")
        expect(page.locator("#menu")).to_be_visible()

    def on_diagram(key):
        expect(panel).to_be_hidden()
        expect(card(key)).to_be_focused()
        expect(card(key)).to_be_in_viewport()
        assert page.evaluate("[scope, [...selected]]") == [0, [key]]
        expect(page.locator("#nodes .node.selected")).to_have_count(1)

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("""() => {
          const doc = clone(examples.waveform);
          for (const n of doc.graph.nodes) {
            if (["amplitude", "initial", "final_v", "waveform_v"].includes(n.id))
              n.label = "計測 / Measurement";
          }
          load(doc, '計測 / Measurement');
        }""")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result.outputs.waveform_v[0]") == 2
        before = snapshot()
        menu("count")
        expect(locate).to_have_count(0)
        page.keyboard.press("Escape")
        menu("amplitude")
        action = locate.inner_text()
        locate.click()
        expect(amplitude).to_be_focused()
        page.click("#dashTabs")
        expect(inputs).to_have_attribute("aria-selected", "true")
        to_node = control.locator(".panelLocate")
        labels.add((action, to_node.inner_text()))
        amplitude.dispatch_event("compositionstart")
        to_node.evaluate("b => b.click()")
        expect(panel).to_be_visible()
        amplitude.dispatch_event("compositionend")
        to_node.press("Enter")
        on_diagram("amplitude")
        assert snapshot() == before

        menu("waveform_v")
        locate.click()
        expect(outputs).to_have_attribute("aria-selected", "true")
        expect(indicator).to_be_focused()
        indicator.locator(".panelLocate").click()
        on_diagram("waveform_v")
        assert snapshot() == before

        menu("amplitude")
        locate.click()
        expect(inputs).to_have_attribute("aria-selected", "true")
        expect(amplitude).to_be_focused()
        # Navigation uses the panel's normal all-or-nothing draft validation.
        original = pulses.input_value()
        amplitude.fill("9")
        pulses.fill('[1,"bad"]')
        outputs.click()
        indicator.locator(".panelLocate").click()
        expect(panel).to_be_visible()
        expect(inputs).to_have_attribute("aria-selected", "true")
        expect(pulses).to_be_focused()
        expect(pulses).to_have_attribute("aria-invalid", "true")
        expect(amplitude).to_have_value("9")
        assert page.evaluate("[node('amplitude').op.constant, undo.length, dirty]") == [4, 0, False]
        pulses.fill(original)
        to_node.click()
        on_diagram("amplitude")
        assert page.evaluate("[node('amplitude').op.constant, undo.length, dirty]") == [9, 1, True]
        page.click("#undo")
        assert page.evaluate("node('amplitude').op.constant") == 4

    # A constant inside a definition shares its ID with a main control.
    page.evaluate("""() => {
      const doc = clone(examples.waveform);
      doc.subgraphs[0].graph.nodes.push({id:'amplitude', op:{constant:17}});
      doc.layout = {};
      load(doc, '共通 ID');
      go(1);
    }""")
    before = snapshot()
    menu("amplitude")
    expect(locate).to_have_count(0)
    page.keyboard.press("Escape")
    page.click("#front")
    control.locator(".panelLocate").click()
    on_diagram("amplitude")
    assert snapshot() == before

    # Stale elements and ambiguous IDs cannot select a different terminal.
    page.click("#front")
    control.locator(".panelLocate").evaluate("""b => {
      const nodes = project.graph.nodes;
      nodes.push(clone(nodes.find(n => n.id === 'amplitude')));
      dashboard();
      b.click();
    }""")
    expect(panel).to_be_visible()
    expect(control).to_have_count(2)
    expect(control.locator(".panelLocate")).to_have_count(0)
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en panel and terminal lookup, tabs, IME, drafts, subgraph and duplicate IDs")
