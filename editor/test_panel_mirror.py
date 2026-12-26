"""UI-022. Detached panel binds to output IDs without owning the running worker."""
import shutil

from playwright.sync_api import sync_playwright, expect

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
fixture = {
    "schema_version": 2, "subgraphs": [], "layout": {},
    "graph": {"nodes": [
        {"id": "a", "op": {"constant": 4}},
        {"id": "b", "op": {"constant": 9}},
        {"id": "p1", "label": "基準 / Reference", "op": "display", "inputs": ["a"]},
        {"id": "p2", "label": "測定 / Reading", "op": "display", "inputs": ["b"]},
    ]},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def open_panel():
        with page.expect_popup() as opened:
            page.click("#dashMirror")
        panel = opened.value
        panel.on("pageerror", lambda e: errors.append(str(e)))
        panel.locator("#mirrorSession").wait_for()
        return panel

    page.evaluate("doc => load(doc, '表示 / Display')", fixture)
    page.click("#front")
    original = snapshot()
    panel = open_panel()
    p1 = panel.locator('.mirrorRow[data-terminal="p1"]')
    p2 = panel.locator('.mirrorRow[data-terminal="p2"]')
    session = panel.locator("#mirrorSession")
    ids = set()
    for lang, label in [("ja", "測定"), ("en", "Reading")]:
        if lang == "en":
            page.click("#lang")
        expect(panel.locator("html")).to_have_attribute("lang", lang)
        expect(p2).to_contain_text(label)
        page.click("#dashRun")
        page.wait_for_function("!job")
        expect(p1.locator("output")).to_have_text("4")
        expect(p2.locator("output")).to_have_text("9")
        sid = session.get_attribute("data-session")
        assert sid and sid not in ids
        ids.add(sid)
        assert snapshot() == original

    page.evaluate("""() => {
        const nodes = project.graph.nodes;
        nodes.push(clone(nodes.find(n => n.id === "p2")));
        syncPanelMirror(true);
        for (let i = 0; i < 25; ++i) syncPanelMirror();
    }""")
    assert panel.locator(".mirrorRow").count() == 2
    expect(p2).to_have_attribute("aria-disabled", "true")
    page.evaluate("() => { project.graph.nodes.pop(); syncPanelMirror(true); }")
    expect(p2.locator("output")).to_have_text("9")
    assert panel.locator(".mirrorRow").count() == 2
    # Removing the first display shifts the array index of the surviving one.
    # A stale result still contains p1, so the binding must check the live graph.
    page.evaluate("""() => {
        const nodes = project.graph.nodes;
        window.removedOutput = nodes.splice(nodes.findIndex(n => n.id === 'p1'), 1)[0];
        report();
    }""")
    expect(p1).to_have_attribute("aria-disabled", "true")
    expect(p2.locator("output")).to_have_text("9")
    assert p2.get_attribute("aria-disabled") != "true"
    assert panel.locator('.mirrorRow[aria-disabled="true"]').count() == 1
    page.evaluate("""() => {
        project.graph.nodes.splice(2, 0, window.removedOutput);
        report();
    }""")
    expect(p1.locator("output")).to_have_text("4")
    assert p1.get_attribute("aria-disabled") != "true"
    assert snapshot() == original
    page.click("#diagram")
    page.click("#debugToggle")
    page.click("#debugStart")
    page.wait_for_function("dbg.state === 'paused'")
    debug_id = page.evaluate("dbg.worker.sessionId")
    assert debug_id and debug_id not in ids
    expect(session).to_have_attribute("data-session", debug_id)
    expect(panel.locator("#mirrorState")).to_have_text("Paused")
    page.click("#debugContinue")
    page.wait_for_function("dbg.state === 'done'")
    expect(session).to_have_attribute("data-session", debug_id)
    expect(p2.locator("output")).to_have_text("9")
    page.click("#debugToggle")
    panel.close()
    page.select_option("#example", label="synchronized")
    page.click("#front")
    original = snapshot()
    panel = open_panel()
    page.click("#dashRun")
    page.wait_for_function("!job || liveCSV.length > 1")
    assert page.evaluate("!!job"), page.inner_text("#report")
    sid = page.evaluate("""() => {
        window.originalWorker = job;
        return String(job.sessionId);
    }""")
    assert sid not in ("", "undefined", "null")
    expect(panel.locator("#mirrorSession")).to_have_attribute("data-session", sid)
    panel.close()
    assert page.evaluate("""sid => job === window.originalWorker &&
        String(job.sessionId) === sid""", sid)
    page.wait_for_function("!job")
    assert page.get_attribute("#liveDAQ", "data-state") == "complete", page.inner_text("#report")
    assert page.evaluate("result?.outputs?.samples") == 400
    assert snapshot() == original
    assert not errors, errors
    browser.close()
    print("OK: ja/en detached output IDs, broken binding, session isolation and mock acquisition")
