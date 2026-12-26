"""Exercise the Phase 3.5 panel, waveform cursor and context actions offline."""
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
    page = browser.new_page(viewport={"width": 1360, "height": 820}, offline=True)
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=30000)

    def run(button="#run"):
        page.click(button)
        page.wait_for_function("!job")
        assert not page.query_selector("#report.error"), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def menu(selector, action):
        page.click(selector, button="right")
        page.click(f'#menu [data-action="{action}"]')

    page.select_option("#example", label="waveform")
    expected = []
    y = 0
    for k in range(16):
        y += ((4 if k % 8 < 4 else 0) - y) / 2
        expected.append(y)
    assert run()["waveform_v"] == expected
    page.click("#report button")
    area = page.locator(".wave-area")
    area.press("Home")
    area.press("ArrowRight")
    assert area.get_attribute("aria-valuenow") == "1"
    assert "3" in page.inner_text(".wave-reading")
    amp = page.locator('[data-input="amplitude"] input[type="number"]')
    amp.fill("8")
    pulses = page.locator('[data-input="pulses"] textarea')
    pulses.fill('[1,"bad"]')
    page.click("#dashRun")
    assert page.inner_text("#dashError")
    assert page.evaluate("node('amplitude').op.constant") == 4
    pulses.fill(str([1, 1, 1, 1, 0, 0, 0, 0] * 2))
    assert run("#dashRun")["waveform_v"] == [v * 2 for v in expected]
    page.click("#lang")
    assert "Front panel" in page.inner_text("#dashboard")
    page.fill('[data-input="alpha"] input[type="number"]', "1")
    assert run()["waveform_v"] == [8, 8, 8, 8, 0, 0, 0, 0] * 2
    amp.fill("6")
    with page.expect_download() as event:
        page.click("#save")
    saved = json.loads(event.value.path().read_bytes())
    assert next(n for n in saved["graph"]["nodes"] if n["id"] == "amplitude")["op"]["constant"] == 6
    page.click("#diagram")
    page.click("#undo")
    assert page.evaluate("node('amplitude').op.constant") == 8
    page.select_option("#example", label="bilingual")
    page.click("#front")
    page.fill('[data-input="command"] textarea', "校正")
    assert run()["show_value"] == 22
    page.click("#diagram")
    # Copy only the selected subgraph. Keep input #2 at its original index.
    before = page.evaluate("""() => {
      node('scaled').after=['gain','offset']
      return str(project)
    }""")
    page.click('[data-id="gain"]')
    page.click('[data-id="scaled"]', modifiers=["Shift"])
    menu('[data-id="scaled"]', "duplicate")
    assert page.evaluate("""() => {
      const copied=[...selected].map(node)
      const gain=copied.find(n=>op(n)==='constant')
      const scaled=copied.find(n=>op(n)==='multiply')
      return copied.length===2 && scaled.inputs[1]===gain.id && scaled.inputs[0]===''
        && scaled.after.length===1 && scaled.after[0]===gain.id
        && node('corrected').inputs[0]==='scaled'
        && node('scaled').inputs[0]==='sample'
    }""")
    page.click("#check")
    page.wait_for_function("!job")
    assert "scaled_copy" in page.inner_text("#report.error")
    page.click('[data-id="sample"] .out')
    page.click('[data-id="scaled_copy"] .pin[data-index="0"]')
    assert page.evaluate("node('scaled_copy').inputs") == ["sample", "gain_copy"]
    assert run()["show_value"] == 22
    page.click("#undo")
    assert page.evaluate("node('scaled_copy').inputs") == ["", "gain_copy"]
    page.click("#undo")
    assert page.evaluate("str(project)") == before
    # With no internal inputs the copy is fully disconnected.
    menu('[data-id="scaled"]', "duplicate")
    assert page.evaluate("node('scaled_copy').inputs") == []
    assert page.evaluate("node('scaled_copy').after") == []
    page.click("#undo")
    assert page.evaluate("str(project)") == before
    menu('[data-id="gain"] .out', "display")
    assert 2 in run().values()
    page.click("#undo")
    page.click("#canvas", position={"x": 10, "y": 10}, button="right")
    page.click('#menu [data-action="add-constant"]')
    assert page.evaluate("nodes().length") == 12
    page.click("#undo")
    page.evaluate("""() => {
        load({schema_version:1,graph:{nodes:[
          {id:'flag',op:{constant:false}},{id:'show',op:'display',inputs:['flag']}
        ]}},'switch')
    }""")
    page.click("#front")
    page.click('[role="switch"]')
    assert run() == {"show": True}
    assert page.evaluate("""() => {
      const p = document.createElement('div')
      const values = Array(1000000).fill(0)
      values[357999]=12
      values[358000]=-3
      const plot = wavePlot(p,values,'test')
      const points=plot.querySelector('polyline').getAttribute('points').split(' ')
      return points.length<2100 && points.some(v=>v.endsWith(',8.0000')) &&
        points.some(v=>v.endsWith(',92.0000')) &&
        wavePlot(p,[], 'empty').querySelector('.wave-empty')!==null &&
        !wavePlot(p,[5,5],'flat').querySelector('polyline').getAttribute('points').includes('NaN')
    }""")
    assert not errors, errors
    print("OK: panel inputs, array validation, waveform, save, undo and menus")
    browser.close()
