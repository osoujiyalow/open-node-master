"""DBG-011. Export only call events, preserving interleaved starts and ends."""
from pathlib import Path
import json
import shutil
import subprocess

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
cli = root / "target/debug/onm-cli"
graph = {"id": "計測", "version": 1}
partial = [
    {"start": {"id": 0}},
    {"start": {"id": 1, "graph": graph, "parent": 0}},
]
complete = partial + [
    {"end": {"id": 1, "status": "succeeded"}},
    {"start": {"id": 2, "graph": graph, "parent": 0}},
    {"end": {"id": 2, "status": "succeeded"}},
    {"end": {"id": 0, "status": "succeeded"}},
]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#callsDialog")
    rows = dialog.locator("#callsRows tr[data-call-id]")
    save = dialog.locator("#callsSave")
    chooser = dialog.locator("#callsFile")

    def snapshot():
        return page.evaluate("str([project, name, scope, dirty, undo, redo])")

    def close(before):
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        assert snapshot() == before

    def debug(button, state):
        page.click("#debug" + button)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("[dbg.error,dbg.at]")

    def roundtrip(expected, done):
        before = snapshot()  # Stepping into a child changes the active graph.
        page.click("#callsOpen")
        count = 3 if done else 2
        expect(rows).to_have_count(count)
        expect(save).to_be_enabled()
        with page.expect_download() as download:
            save.click()
        saved = download.value
        assert saved.suggested_filename.endswith(".json")
        assert ("partial" in saved.suggested_filename) == (not done)
        data = saved.path().read_bytes()
        events = json.loads(data.decode("utf-8"))
        # The CLI accepts omitted and explicit null optional links. Reject
        # any extra payload such as node values, labels, or document names.
        for event in events:
            if "start" in event:
                start = event["start"]
                for key in ("graph", "parent", "origin"):
                    if start.get(key) is None:
                        start.pop(key, None)
        assert events == expected, events
        assert b"private-reading" not in data and b"18379" not in data
        if cli.is_file():
            records = json.loads(subprocess.check_output([str(cli), "call-history", str(saved.path())]))
            assert [r["id"] for r in records] == list(range(count))
            assert all(r["status"] == ("succeeded" if done else None) for r in records)
            assert all(r["parent"] == {"known": 0} and r["graph"] == graph for r in records[1:])
        chooser.set_input_files(root / "examples/call_history.json")
        expect(rows).to_have_count(4)
        expect(save).to_be_disabled()
        chooser.set_input_files({"name": "履歴.json", "mimeType": "application/json", "buffer": data})
        expect(rows).to_have_count(count)
        expect(save).to_be_disabled()
        assert rows.evaluate_all("rs => rs.map(r => r.dataset.callId)") == [str(i) for i in range(count)]
        expect(rows.nth(1)).to_contain_text("計測")
        assert not page.locator("#callsError").inner_text()
        page.click("#callsRestore")
        expect(save).to_be_enabled()
        close(before)

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("""() => {
            const doc = structuredClone(examples.typed_call);
            doc.graph.nodes[0].op.constant.value = '18379';
            doc.graph.nodes[0].label = 'private-reading';
            const extra = structuredClone(doc.graph.nodes[1]);
            extra.id = 'second';
            extra.after = ['invoke'];
            doc.graph.nodes.push(extra);
            load(doc, 'private-reading');
        }""")
        before = snapshot()
        page.click("#debugToggle")
        page.click("#callsOpen")
        labels.add(save.inner_text())
        expect(save).to_be_disabled()
        close(before)
        page.click('#nodes [data-id="invoke"]')
        page.keyboard.press("F9")
        debug("Start", "paused")
        debug("Continue", "paused")
        assert page.evaluate("dbg.at.id") == "invoke"
        debug("Into", "paused")
        assert page.evaluate("dbg.at.frame") == 1
        roundtrip(partial, False)
        assert page.evaluate("dbg.state === 'paused' && !!dbg.worker && !result")
        debug("Continue", "done")
        output = page.evaluate("str(result.outputs)")
        roundtrip(complete, True)
        assert page.evaluate("str(result.outputs)") == output
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en call-only saves, nested pause, ordered sibling ends, file roundtrip, external save disabled")
