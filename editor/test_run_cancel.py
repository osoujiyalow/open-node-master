"""Cancel a real JSPI run from the toolbar while a While is inside a Sequence."""
from copy import deepcopy
import json
from pathlib import Path
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
warmup = json.loads((root / "examples/phase25/warmup.onm").read_text(encoding="utf-8"))
long_run = deepcopy(warmup)


def node(doc, body, name):
    definition = next(d for d in doc["subgraphs"] if d["id"] == body)
    return next(n for n in definition["graph"]["nodes"] if n["id"] == name)


# The stop rule is squared error < squared tolerance. Zero makes it always false.
node(long_run, "heat", "tolerance")["op"]["constant"] = 0
node(long_run, "heat", "settled")["op"]["while_loop"]["max_iterations"] = 30000
failing_cleanup = deepcopy(long_run)
node(failing_cleanup, "reset", "standby")["op"] = "divide"  # original / off = 20 / 0

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(25000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    assert page.evaluate("!!(WebAssembly.Suspending && WebAssembly.promising)")
    # Attach only a listener. The editor creates the real worker and handles all
    # messages, including the one that releases the run button after cleanup.
    page.evaluate("""() => {
        window.cancelAtCheckpoint = false;
        window.cancelClicks = 0;
        window.Worker = class extends Worker {
            constructor(...args) {
                super(...args);
                this.addEventListener('message', ({data}) => {
                    if (this !== job || !data?.checkpoint || !window.cancelAtCheckpoint) return;
                    window.cancelAtCheckpoint = false;
                    window.cancelClicks++;
                    document.getElementById('run').click();
                    document.getElementById('run').click();
                    window.stoppingModal = !!job?.waitDialog?.matches(':modal');
                });
            }
        };
    }""")

    def run_warmup():
        page.evaluate("doc => load(doc, 'warmup')", warmup)
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"reading_c": [27.5, 0.5]}, page.inner_text("#report")
        assert page.locator("#run").is_enabled()

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        run_warmup()
        for doc, failing in [(failing_cleanup, True), (long_run, False)]:
            page.evaluate("doc => load(doc, '取消 / Cancel')", doc)
            before = page.evaluate("str([project, undo, redo, dirty])")
            button = page.inner_text("#run")
            page.evaluate("() => { window.cancelClicks = 0; window.cancelAtCheckpoint = true; }")
            page.click("#run")
            page.wait_for_function("!job")
            message = page.inner_text("#report")
            assert page.evaluate("window.cancelClicks") == 1, message
            assert page.evaluate("window.stoppingModal && !document.querySelector('dialog:modal')")
            assert "CANCELLED" in message and "ITERATION_LIMIT" not in message, message
            assert ("DIV_ZERO" in message) == failing, message
            if failing:
                assert message.index("CANCELLED") < message.index("DIV_ZERO"), message
                assert "run[cleanup]/reset@1/standby" in message, message
            assert page.evaluate("!result?.outputs && !result?.trace")
            assert "reading_c" not in message
            assert page.evaluate("str([project, undo, redo, dirty])") == before
            assert page.locator("#run").is_enabled() and page.inner_text("#run") == button
            run_warmup()
            assert page.evaluate("window.cancelClicks") == 1

    # Fallback when JSPI is absent. Stop must terminate immediately.
    page.evaluate("""() => {
        Object.defineProperty(WebAssembly, "Suspending", {value:undefined});
        Object.defineProperty(WebAssembly, "promising", {value:undefined});
    }""")
    run_warmup()
    page.evaluate("doc => load(doc, 'fallback')", long_run)
    assert page.evaluate("""() => {
        $("run").click();
        if (!job || job.cooperative) return false;
        $("run").click();
        return !job && !result && $("report").textContent === "Stopped";
    }""")
    run_warmup()
    assert not errors, errors
    browser.close()
    print("OK: ja/en JSPI toolbar cancellation, cleanup error, no partial outputs and fresh run")
