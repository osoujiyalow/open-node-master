"""Exercise the shared Run, Stop and Pause/Resume controls with real offline workers."""
from pathlib import Path
import re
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
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 940})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    run = page.locator("header #run")
    stop = page.locator("header #toolbarStop")
    pause = page.locator("header #toolbarPause")
    page.select_option("#example", label="warmup")
    long_run = page.evaluate("project")
    heat = next(d for d in long_run["subgraphs"] if d["id"] == "heat")
    inputs = {n["id"]: n for n in heat["graph"]["nodes"]}
    inputs["tolerance"]["op"]["constant"] = 0
    inputs["settled"]["op"]["while_loop"]["max_iterations"] = 30000

    def snapshot():
        return page.evaluate("str([project, dirty, undo, redo])")

    def controls(state):
        active = state in ("running", "paused")
        expect(stop).to_be_visible()
        expect(pause).to_be_visible()
        expect(run).to_be_enabled(enabled=not active)
        expect(stop).to_be_enabled(enabled=active)
        expect(pause).to_be_enabled(enabled=active)
        expect(run).to_contain_text("実行" if lang == "ja" else "Run")
        expect(stop).to_have_accessible_name(re.compile("停止" if lang == "ja" else "Stop", re.I))
        if state == "paused":
            label = "再開|続行" if lang == "ja" else "Resume|Continue"
        else:
            label = "一時停止" if lang == "ja" else "Pause"
        expect(pause).to_have_accessible_name(re.compile(label, re.I))
        assert page.evaluate("[!!job, !!dbg.worker]") == [False, active]

    def check_header():
        for control in (run, stop, pause):
            expect(control).to_be_in_viewport(ratio=1)
        boxes = [control.bounding_box() for control in (run, stop, pause)]
        for a, b in zip(boxes, boxes[1:]):
            assert a["x"] + a["width"] <= b["x"], boxes
            assert abs(a["y"] + a["height"]/2 - b["y"] - b["height"]/2) < 1, boxes

    def debug_state(state):
        page.wait_for_function("expected => dbg.state === expected", arg=state)
        expect(page.locator("#debugBar")).to_have_attribute("data-state", state)
        controls(state)
        expect(page.locator("#debugStop")).to_be_enabled(enabled=state in ("running", "paused"))
        expect(page.locator("#debugContinue")).to_be_enabled(enabled=state == "paused")
        expect(page.locator("#debugPause")).to_be_enabled(enabled=state == "running")

    def start_debug():
        if not page.locator("#debugBar").is_visible():
            page.click("#debugToggle")
        page.click("#debugStart")
        debug_state("paused")
        assert page.evaluate("!!dbg.at && !result")

    def cancel(action):
        # Attach to the actual job after Run. Click on its first checkpoint so
        # even fast hosts stop in the While, before natural completion.
        page.evaluate("""action => {
          window.toolbarTest = null;
          $("run").click();
          const worker = job;
          if (!worker?.cooperative) throw Error("Expected a JSPI run");
          worker.addEventListener("message", ({data}) => {
            if (worker !== job || !data.checkpoint || worker.stopping) return;
            const status = {run:$("run").innerText, stop:!$("toolbarStop").disabled,
              pause:!$("toolbarPause").disabled};
            $(action).click();
            $(action).click();
            status.stopping = !!worker.stopping && worker.waitDialog?.matches(":modal");
            window.toolbarTest = status;
          });
        }""", action)
        page.wait_for_function("!job")
        info = page.evaluate("window.toolbarTest")
        assert info and info["stop"] and info["pause"] and info["stopping"], info
        assert ("停止" if lang == "ja" else "Stop") in info["run"]
        expect(page.locator("#report")).to_contain_text("CANCELLED")
        assert page.evaluate("!result && !document.querySelector('dialog:modal')")
        controls("idle")

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '停止試験')", long_run)
        before = snapshot()
        controls("idle")
        for width in (1280, 1440):
            page.set_viewport_size({"width": width, "height": 940})
            check_header()
        cancel("run")
        page.click("#front")
        check_header()
        cancel("toolbarStop")
        page.click("#diagram")
        assert snapshot() == before

        # Pause and resume the same debug session. The first stop is the
        # debugger's entry pause. The second must result from the toolbar.
        start_debug()
        ticket, session = page.evaluate("[dbg.ticket, dbg.worker.sessionId]")
        page.dispatch_event("#search", "compositionstart")
        pause.evaluate("b => b.click()")
        assert page.evaluate("[dbg.state, dbg.ticket]") == ["paused", ticket]
        page.dispatch_event("#search", "compositionend")
        pause.click()
        debug_state("running")
        pause.click()
        debug_state("paused")
        assert page.evaluate("dbg.ticket") != ticket
        assert page.evaluate("dbg.worker.sessionId") == session
        stop.click()
        debug_state("stopped")
        assert page.evaluate("!result && !dbg.at")
        start_debug()
        page.click("#debugContinue")
        debug_state("running")
        stop.click()
        debug_state("stopped")
        assert page.evaluate("!result && !dbg.at")
        assert snapshot() == before

        # Completion must also release the controls and allow an ordinary run.
        page.select_option("#example", label="bilingual")
        before = snapshot()
        start_debug()
        pause.click()
        debug_state("done")
        assert page.evaluate("result?.outputs?.show_value") == 42
        run.click()
        page.wait_for_function("!job")
        controls("idle")
        assert page.evaluate("result?.outputs?.show_value") == 42
        assert snapshot() == before

    # Without JSPI a dedicated stop terminates immediately. A second click
    # after the worker is gone must not start another execution.
    page.evaluate("doc => load(doc, 'Fallback')", long_run)
    assert page.evaluate("""() => {
        Object.defineProperty(WebAssembly, "Suspending", {value:undefined});
        Object.defineProperty(WebAssembly, "promising", {value:undefined});
        $("run").click();
        if (!job || job.cooperative || $("toolbarStop").disabled) return false;
        $("toolbarStop").click();
        $("toolbarStop").click();
        return !job && !result && $("report").textContent === "Stopped";
    }""")
    controls("idle")
    assert not errors, errors
    browser.close()
    print("OK: ja/en shared toolbar, ordinary cancellation, debug pause/resume, stop and completion")
