"""Run the real WASI debugger in an offline Chromium worker via JSPI."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(10000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept("0 >= 11") if d.type == "prompt" else d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def mark(selector, kind):
        page.click(selector, button="right")
        page.click(f'#menu [data-action="{kind}"]')

    def command(action, state="paused"):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("[dbg.error,dbg.at,dbg.state]")
        return page.evaluate("dbg.at")

    original = page.evaluate("str(project)")
    mark('[data-id="corrected"] .pin:not(.out):nth-of-type(2)', "probe")
    mark('[data-id="corrected"]', "breakpoint")
    assert command("Start")["id"] == "command"
    assert page.evaluate("dbg.values.size") == 0
    assert command("Continue")["inputs"] == [40, 2]
    assert page.inner_text(".watch-value") == "40"
    assert page.locator(".debugCurrent").get_attribute("data-id") == "corrected"
    assert page.locator("path.debugEdge").count() > 0
    assert not page.evaluate("dbg.values.has(debugKey(null,'corrected'))")
    # A stale acknowledgement must never fire the waiting node.
    page.evaluate("dbg.worker.postMessage({ticket:dbg.ticket-1,command:'continue'})")
    page.click("#lang")
    assert page.evaluate("dbg.state==='paused' && !result")
    assert command("Over")["id"] == "show_value"
    command("Continue", "done")
    assert page.evaluate("result.outputs.show_value") == 42
    page.click("#watch-tab-measurements")
    assert page.evaluate("dbg.memory>0 && dbg.reserved>0 && dbg.ns>=0")
    assert page.locator("#watch-measurements tbody tr").count() == 11
    assert page.evaluate("str(project)") == original

    page.select_option("#example", label="inspection")
    assert page.evaluate("!dbg.probes.size && !dbg.breaks.size")
    page.click('[data-id="inspect"]')
    page.keyboard.press("F9")
    command("Start")
    assert command("Continue")["id"] == "inspect"
    child = command("Into")
    assert child["depth"] == 1 and child["graph"] == {"id":"温度判定", "version":1}
    assert page.evaluate("current().id") == "温度判定"
    assert command("Out")["depth"] == 0
    command("Continue", "done")
    assert page.evaluate("result.outputs") == {"difference_c":2.5,"over_limit":True}

    page.select_option("#example", label="energy")
    mark('[data-id="integral"]', "breakpoint")
    page.select_option("#where", index=1)
    mark('[data-id="total"]', "probe")
    mark('[data-id="total"]', "breakpoint")
    page.click('#watch-breakpoints [data-node="total"] [data-action="condition"]')
    page.select_option("#where", index=0)
    command("Start")
    assert command("Continue")["id"] == "integral"
    # A child breakpoint wins even if stepping over the entire loop.
    third = command("Over")
    assert third["inputs"] == [11,7] and third["id"] == "total"
    assert page.inner_text(".watch-value") == "11"
    fourth = command("Continue")
    assert fourth["frame"] != third["frame"] and fourth["inputs"] == [18,6]
    command("Continue","done")
    assert page.evaluate("result.outputs.history_j") == [5,11,18,24]
    assert page.evaluate("dbg.values.get(debugKey(debugGraph(),'total')).count") == 4
    command("Start")
    command("Stop","stopped")
    assert page.evaluate("!dbg.worker && result===null")

    page.evaluate("""() => {
        load(examples.energy, 'test')
        change(()=>{node('interval').op.constant=0;node('mean').inputs[1]='interval'})
    }""")
    page.click("#debugToggle")
    command("Start")
    command("Continue","error")
    assert "DIV_ZERO" in page.inner_text("#watch-error")
    assert page.evaluate("!result && !dbg.worker")
    # Pause a running loop, then edit the diagram. A stale worker must not update it.
    page.evaluate("""() => {
      load({schema_version:2,graph:{nodes:[]},subgraphs:[],layout:{}},'long')
      add('constant');add('constant');node('constant2').op.constant=100000
      add('for_loop')
      connect(node('for_loop1'),0,'constant2')
      connect(node('for_loop1'),1,'constant1')
    }""")
    page.click("#debugToggle")
    command("Start")
    page.click("#debugContinue")
    page.click("#debugPause")
    page.wait_for_function("dbg.state==='paused'")
    page.evaluate("change(()=>project.graph.nodes.find(n=>n.id==='constant2').op.constant=1)")
    assert page.evaluate("!dbg.worker && dbg.state==='stopped' && !dbg.values.size")
    page.select_option("#example", label="bilingual")
    page.click('[data-id="gain"]')
    page.keyboard.press("F9")
    page.keyboard.press("Delete")
    assert page.evaluate("!dbg.breaks.size")
    assert not errors, errors
    print("OK: live pause, probes, step into/over/out, conditional loop stops, metrics and cancellation")
    browser.close()
