"""Run with Python Playwright after build.py. No network, devices or Windows IME."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

page = DEFAULT_HTML
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    a = browser.new_page(viewport={"width": 1440, "height": 900}, offline=True)
    a.set_default_timeout(30000)
    errors = []
    a.on("pageerror", lambda e: errors.append(str(e)))
    a.on("dialog", lambda d: d.accept("計算") if d.type == "prompt" else d.accept())
    a.set_content(page.read_text(encoding="utf-8"), timeout=30000)

    def run():
        a.click("#run")
        a.wait_for_function("!job")
        assert not a.query_selector("#report.error"), a.inner_text("#report")
        return a.evaluate("result.outputs")

    assert run() == {"show_bytes": 12, "show_length": 4, "show_value": 42}
    a.click('#trace')
    assert "command" in a.inner_text("#report")
    a.click('[data-id="sample"]')
    # Focus moves before the simulated delayed commit. Never replace either field.
    for lang in ["ja", "en"]:
        if lang == "en":
            a.click("#lang")
        failure = a.evaluate("""async () => {
            const [x,y]=document.querySelectorAll('.key')
            y.value='停止'
            for(let i=0;i<100;i++){
              const start=performance.now()
              x.focus()
              x.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}))
              x.value='そくていかいし'
              x.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',isComposing:true,bubbles:true}))
              y.focus()
              x.value='測定開始'
              x.dispatchEvent(new CompositionEvent('compositionend',{data:x.value,bubbles:true}))
              await new Promise(requestAnimationFrame)
              const elapsed = performance.now() - start
              if(!x.isConnected || y.value !== '停止' || job || elapsed > 2000)
                return {iteration:i, connected:x.isConnected, preserved:y.value === '停止',
                        running:!!job, elapsedMs:elapsed}
            }
            return null
        }""")
        assert failure is None, (lang, failure)
    a.locator(".key").nth(1).fill("測定開始")
    a.click(".primary")
    assert "Duplicate" in a.inner_text("#report")
    for i, key in enumerate(["測定開始", "停止", "か\u3099", "が"]):
        a.locator(".key").nth(i).fill(key)
    a.click(".primary")
    a.click("#undo")
    a.click("#redo")
    with a.expect_download() as event:
        a.click("#save")
    data = event.value.path().read_bytes()
    assert json.loads(data)["schema_version"] == 2
    case = next(n for n in json.loads(data)["graph"]["nodes"] if n["id"] == "sample")["op"]["case"]
    assert sorted(case["arms"]) == sorted(["測定開始", "停止", "か\u3099", "が"])
    a.click("#lang")
    a.set_input_files("#file", {"name":"テスト.onm","mimeType":"application/json","buffer":data})
    a.wait_for_function("!job && name==='テスト'")
    assert a.evaluate("result===null")
    assert run()["show_value"] == 42
    a.click('[data-id="scaled"]')
    a.click('[data-id="corrected"]', modifiers=["Shift"])
    a.click('[data-id="scaled"]', button="right")
    a.click('#menu [data-action="extract"]')
    assert run()["show_value"] == 42
    a.dblclick('[data-id="corrected"]')
    assert a.evaluate("current().id") == "計算"
    for key in a.evaluate("Object.keys(examples)"):
        a.select_option("#example", label=key)
        assert run(), key
    a.select_option("#example", index=1)
    a.fill("#search","constant")
    a.locator("#palette button").first.drag_to(a.locator("#canvas"),target_position={"x":150,"y":200})
    a.fill("#search","値の監視")
    a.locator("#palette button").first.click()
    a.click('[data-id="constant1"] .out')
    a.click('[data-id="display1"] .pin:not(.out)')
    assert run() == {"display1":0}
    a.click('[data-id="display1"] .pin:not(.out)',button="right")
    a.click('#menu [data-action="disconnect"]')
    a.click("#check")
    a.wait_for_selector("#report.error")
    a.click("#undo")
    assert run() == {"display1":0}
    for key, expected in [("for_loop", 3), ("while_loop", 2), ("sequence", 2)]:
        a.evaluate("""key => {
          load({graph:{nodes:[]},schema_version:1},'test')
          add('constant');add('constant');node('constant2').op.constant=3
          add(key);add('display')
          connect(node(key+'1'),0,'constant1')
          if(key==='for_loop'){
              connect(node(key+'1'),0,'constant2')
              connect(node(key+'1'),1,'constant1')
          }
          connect(node('display1'),0,key+'1')
        }""", key)
        assert run() == {"display1":expected}, key
    a.evaluate("""() => {
        load(examples.bilingual,'test')
        selected=new Set(['characters','bytes'])
        extract()
    }""")
    assert run() == {"show_bytes":12,"show_length":4,"show_value":42}
    assert not errors, errors
    print("OK: bilingual IME simulation, UTF-8 roundtrip, subgraph, all examples, drag, wire, diagnostics")
    browser.close()
