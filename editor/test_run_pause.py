"""Shared toolbar pause/resume against a real cancellable WASM worker, offline."""
from copy import deepcopy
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


def node(doc, body, name):
    graph = next(d for d in doc["subgraphs"] if d["id"] == body)
    return next(n for n in graph["graph"]["nodes"] if n["id"] == name)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 940})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    assert page.evaluate("!!(WebAssembly.Suspending && WebAssembly.promising)")
    run = page.locator("#run")
    stop = page.locator("#toolbarStop")
    pause = page.locator("#toolbarPause")
    page.select_option("#example", label="warmup")
    warmup = page.evaluate("project")
    long_run = deepcopy(warmup)
    node(long_run, "heat", "tolerance")["op"]["constant"] = 0
    node(long_run, "heat", "settled")["op"]["while_loop"]["max_iterations"] = 30000
    failing = deepcopy(long_run)
    node(failing, "reset", "standby")["op"] = "divide"
    # A finite variant runs exactly 2048 iterations (index > 2046).
    finite = deepcopy(long_run)
    node(finite, "heat", "tolerance")["op"]["constant"] = 2046
    node(finite, "approach", "done")["inputs"] = ["index", "tolerance"]

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def load(doc):
        page.evaluate("doc => load(doc, '一時停止 / Pause')", doc)
        return snapshot()

    def idle():
        expect(stop).to_be_disabled()
        expect(pause).to_be_disabled()
        expect(run).to_be_enabled()
        expect(run).to_contain_text("実行" if lang == "ja" else "Run")
        assert page.evaluate("!job && !dbg.worker && !document.querySelector('dialog:modal')")

    def paused():
        page.wait_for_function("!job || Number.isInteger(job.pauseTicket) && job.pauseTicket > 0")
        assert page.evaluate("job === window.activeRun && !job.pausePending && !dbg.worker && !result"), page.inner_text("#report")
        expect(pause).to_be_enabled()
        expect(stop).to_be_enabled()
        expect(pause).to_have_accessible_name(re.compile("続行|再開" if lang == "ja" else "Continue|Resume", re.I))
        return page.evaluate("job.pauseTicket")

    def start():
        # Trigger the UI after the first committed batch, inside the While.
        # A synchronous snapshot distinguishes a request from a confirmed pause.
        page.evaluate("""() => {
            $("run").click();
            const active = window.activeRun = job;
            if (!active?.cooperative) throw Error("Expected a cancellable JSPI run");
            window.requested = false;
            window.invalid = false;
            active.addEventListener("message", ({data}) => {
                if (active !== job) return;
                if (data.invalidResume) window.invalid = true;
                if (!data.checkpoint || window.requested) return;
                $("toolbarPause").click();
                window.requested = active.pausePending === true && active.pauseTicket == null;
            });
        }""")
        ticket = paused()
        assert page.evaluate("window.requested")
        return ticket

    def cancel(failed):
        page.evaluate("""() => {
            $("toolbarStop").click();
            $("toolbarStop").click();
            if (!job?.stopping || !job.waitDialog?.matches(":modal"))
                throw Error("Cleanup must finish before leaving the run");
        }""")
        page.wait_for_function("!job")
        message = page.inner_text("#report")
        assert "CANCELLED" in message and "ITERATION_LIMIT" not in message, message
        assert ("DIV_ZERO" in message) == failed, message
        if failed:
            assert message.index("CANCELLED") < message.index("DIV_ZERO"), message
            assert message.count("run[cleanup]/reset@1/standby") == 1, message
        assert page.evaluate("!result?.trace && !result?.outputs")
        idle()

    def excluded(live):
        assert page.evaluate("""live => {
            $("run").click();
            if (!job || job.cooperative || job.live !== live || !$("toolbarPause").disabled) return false;
            $("toolbarPause").click();
            if (job.pausePending || job.pauseTicket != null) return false;
            $("toolbarStop").click();
            return !job && !result;
        }""", live)
        idle()

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        idle()
        before = load(long_run)
        first = start()
        session = page.evaluate("job.sessionId")
        page.dispatch_event("#search", "compositionstart")
        pause.evaluate("b => b.click()")
        assert page.evaluate("job.pauseTicket") == first
        page.dispatch_event("#search", "compositionend")
        assert page.evaluate("""() => {
            $("toolbarPause").click();
            return job === window.activeRun && !job.pausePending && job.pauseTicket == null;
        }""")
        expect(pause).to_have_accessible_name(re.compile("一時停止" if lang == "ja" else "Pause", re.I))
        pause.click()
        second = paused()
        assert second != first and page.evaluate("job.sessionId") == session
        # Replay the old ticket against the still suspended worker.
        page.evaluate("old => job.postMessage({resume:old})", first)
        page.wait_for_function("!job || window.invalid")
        assert page.evaluate("window.invalid")
        assert paused() == second
        cancel(False)
        assert snapshot() == before

        before = load(failing)
        page.click("#front")
        with page.expect_popup() as opened:
            page.click("#dashMirror")
        mirror = opened.value
        start()
        label = "一時停止中" if lang == "ja" else "Paused"
        expect(page.locator("#dashRunStatus")).to_have_text(label)
        expect(mirror.locator("#mirrorState")).to_have_text(label)
        expect(mirror.locator("#mirrorSession")).to_have_attribute("data-session", page.evaluate("job.sessionId"))
        cancel(True)
        expect(mirror.locator("#mirrorState")).not_to_have_text(label)
        mirror.close()
        expect(page.locator("#dashboard")).to_be_visible()
        page.click("#diagram")
        assert snapshot() == before

        before = load(finite)
        page.click("#split")
        start()
        expect(page.locator("#dashRunStatus")).to_have_text(label)
        expect(page.locator("#status")).to_have_text(label)
        remaining = page.evaluate("job.remaining")
        assert 0 < remaining < 15000
        page.evaluate("""() => {
            const budget = job.remaining;
            $("toolbarPause").click();
            if (job.deadline > performance.now() + budget) throw Error("deadline reset");
        }""")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"reading_c": [28, 0]}, page.inner_text("#report")
        assert page.evaluate("result.trace.filter(m => m.id.endsWith('/done')).length") == 2048
        expect(page.locator("main.splitView")).to_be_visible()
        idle()
        page.click("#diagram")
        assert snapshot() == before

        # Cancel before the worker acknowledges the request. A late
        # acknowledgement must never strand cleanup in the paused state.
        load(failing)
        page.evaluate("""() => {
            $("run").click();
            const worker = job;
            worker.addEventListener("message", ({data}) => {
              if (job !== worker || !data.checkpoint) return;
              $("toolbarPause").click();
              window.waitingLabel = $("toolbarPause").disabled && $("status").textContent;
              $("toolbarStop").click();
            });
        }""")
        page.wait_for_function("!job")
        assert page.evaluate("window.waitingLabel") == ("一時停止待ち…" if lang == "ja" else "Pausing…")
        message = page.inner_text("#report")
        assert "CANCELLED" in message and "DIV_ZERO" in message, message
        idle()

        page.select_option("#example", label="synchronized")
        excluded(True)
        page.click("#liveClose")

    # Ordinary runs in browsers without JSPI keep the immediate stop path.
    page.evaluate("""() => {
        Object.defineProperty(WebAssembly, "Suspending", {value:undefined});
        Object.defineProperty(WebAssembly, "promising", {value:undefined});
    }""")
    load(long_run)
    excluded(False)
    load(warmup)
    run.click()
    page.wait_for_function("!job")
    assert page.evaluate("result?.outputs") == {"reading_c": [27.5, 0.5]}
    idle()
    assert not errors, errors
    browser.close()
    print("OK: ja/en normal pause, same session, stale ticket, cleanup, completion, DAQ and JSPI fallback")
