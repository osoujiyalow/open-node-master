"""Read a probe's previous firing without starting or resuming any execution."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def body(version):
    return {"id": "計測", "version": version, "output": "result", "graph": {"nodes": [
        {"id": "x", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "zero", "op": {"constant": 0}},
        {"id": "result", "op": "add", "inputs": ["x", "zero"]},
    ]}}


ref = {"id": "計測", "version": 1}
project = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "zero", "op": {"constant": 0}},
        {"id": "five", "op": {"constant": 5}},
        {"id": "other", "op": {"constant": 90}},
        {"id": "first", "op": {"call": ref}, "inputs": ["zero"]},
        {"id": "middle", "op": {"call": {**ref, "version": 2}},
         "inputs": ["other"], "after": ["first"]},
        {"id": "second", "op": {"call": ref}, "inputs": ["five"], "after": ["middle"]},
        {"id": "out", "op": "display", "inputs": ["second"]},
    ]},
    "subgraphs": [body(1), body(2)],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.commands = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(msg, ...rest) {
            if (msg?.debug || msg?.run || msg?.command) ++window.commands;
            return post.call(this, msg, ...rest);
        };
    }""")
    dialog = page.locator("#probeHistory")
    firing = dialog.locator("#probeFiring")
    inspect = dialog.locator("#probeInspect")
    snapshot = dialog.locator("#probeSnapshot")

    def mark(name, kind):
        page.click(f'#nodes [data-id="{name}"]', button="right")
        page.click(f'#menu [data-action="{kind}"]')

    def debug(action, state):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")

    def unchanged():
        return page.evaluate("""str([project, dirty, undo, redo, scope, dbg.state, dbg.at, dbg.ticket,
            [...dbg.values], dbg.transfers.length, result, window.commands])""")

    def show(node):
        page.click("#watch-tab-probes")
        control = page.locator(f'#watch-probes [data-node="{node}"] [data-action="history"]')
        labels.add(control.inner_text())
        control.click()
        expect(dialog).to_be_visible()

    def check(index, state, value=None):
        firing.fill(str(index))
        inspect.click()
        expect(snapshot).to_have_attribute("data-state", state)
        if value is not None:
            expect(snapshot).to_contain_text("number")
            expect(snapshot.locator("code")).to_have_text(str(value))
        else:
            assert snapshot.inner_text().strip()
            expect(snapshot.locator("code")).to_have_count(0)

    def close(before):
        dialog.locator("#probeClose").click()
        expect(dialog).not_to_be_visible()
        assert unchanged() == before

    labels, pending = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '再呼び出し')", project)
        mark("out", "breakpoint")
        page.select_option("#where", index=1)
        mark("result", "probe")
        page.select_option("#where", index=0)
        debug("Start", "paused")
        debug("Continue", "paused")
        assert page.evaluate("dbg.at.id") == "out"
        before = unchanged()
        show("result")
        check(1, "observed", 0)
        expect(snapshot).to_contain_text("フレーム 1" if lang == "ja" else "Frame 1")
        check(2, "observed", 5)
        expect(snapshot).to_contain_text("フレーム 3" if lang == "ja" else "Frame 3")
        firing.fill("1")
        firing.dispatch_event("compositionstart")
        inspect.click()
        expect(snapshot.locator("code")).to_have_text("5")
        firing.dispatch_event("compositionend")
        check(0, "invalid")
        check(1.5, "invalid")
        check(3, "pending")
        pending.add(snapshot.inner_text())
        check(1, "observed", 0)
        close(before)
        debug("Continue", "done")
        assert page.evaluate("result.outputs") == {"out": 5}
        before = unchanged()
        show("result")
        check(2, "observed", 5)
        check(1, "observed", 0)
        close(before)

        # A new run must not expose a firing from the preceding session.
        debug("Start", "paused")
        before = unchanged()
        show("result")
        check(1, "pending")
        close(before)
        debug("Stop", "stopped")

    # 400 firings of next fit by themselves. The other five child nodes per
    # iteration push the global completion ring beyond its 1024-event limit.
    page.evaluate("""() => {
        const doc = structuredClone(examples.early_exit);
        doc.graph.nodes.find(n => n.id === "count").op.constant = 400;
        doc.graph.nodes.find(n => n.id === "loop").op.for_loop.early_exit = false;
        load(doc, "履歴の上限");
    }""")
    page.select_option("#where", index=1)
    mark("next", "probe")
    page.select_option("#where", index=0)
    debug("Start", "paused")
    debug("Continue", "done")
    assert page.evaluate("result.outputs.final") == 402
    before = unchanged()
    show("next")
    check(400, "observed", 402)
    check(1, "expired")
    check(401, "pending")
    check(399, "observed", 401)
    close(before)
    # Large UTF-8 graph IDs exhaust the byte budget before 1024 completions.
    page.evaluate("""() => {
        const doc = structuredClone(examples.early_exit);
        doc.graph.nodes.find(n => n.id === "count").op.constant = 140;
        const loop = doc.graph.nodes.find(n => n.id === "loop").op.for_loop;
        loop.early_exit = false;
        loop.body.id = doc.subgraphs[0].id = "測定".repeat(480);
        load(doc, "バイト上限");
    }""")
    page.select_option("#where", index=1)
    mark("next", "probe")
    page.select_option("#where", index=0)
    debug("Start", "paused")
    debug("Continue", "done")
    assert page.evaluate("dbg.historyBytes <= 2097152 && dbg.history.length < 840")
    show("next")
    check(1, "expired")
    check(139, "observed", 141)
    page.evaluate("resetDebug()")
    expect(dialog).not_to_be_visible()
    assert len(labels) == len(pending) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en probe firing, zero, version isolation, new session, eviction, no replay")
