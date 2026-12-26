"""DBG-010. Export an interrupted and a completed JSPI debug run without values."""
import json
from pathlib import Path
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
graph = {"id": "計測", "version": 2}
project = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "label": "private-reading", "op": {"constant": 321}},
        {"id": "order", "op": {"constant": "private-payload"}},
        {"id": "first", "op": {"call": graph}, "inputs": ["seed"], "after": ["order"]},
        {"id": "second", "op": {"call": graph}, "inputs": ["first"]},
        {"id": "out", "op": "display", "inputs": ["second"]},
    ]},
    "subgraphs": [{**graph, "output": "double", "graph": {"nodes": [
        {"id": "x", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "double", "op": "add", "inputs": ["x", "x"]},
    ]}}],
}
edges = [
    (None, "seed", "first", 0, 0),
    (graph, "x", "double", 0, 1),
    (graph, "x", "double", 1, 1),
    (None, "first", "second", 0, 0),
    (graph, "x", "double", 0, 2),
    (graph, "x", "double", 1, 2),
    (None, "second", "out", 0, 0),
]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#transferDialog")
    button = page.locator("#transfersOpen")
    save = dialog.locator("#transferSave")
    restore = dialog.locator("#transferRestore")
    chooser = dialog.locator("#transferFile")
    warning = dialog.locator("#transferWarning")
    rows = dialog.locator("#transferRows tr")
    downloads = []
    page.on("download", lambda d: downloads.append(d.suggested_filename))

    def snapshot():
        return page.evaluate("str([project, name, dirty, scope, undo, redo, dbg.state, dbg.at, result])")

    def debug(action, state):
        page.click("#debug" + action)
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == state, page.evaluate("[dbg.error, dbg.at]")

    def export(done):
        before = snapshot()
        button.click()
        expect(dialog).to_be_visible()
        expect(rows).to_have_count(5 if done else 4)
        expect(save).to_be_enabled()
        if done:
            expect(warning).not_to_be_visible()
        else:
            expect(warning).to_be_visible()
        labels.add((save.inner_text(), restore.inner_text()))
        n = len(downloads)
        page.dispatch_event("#transferSpeed", "compositionstart")
        save.click()
        page.dispatch_event("#transferSpeed", "compositionend")
        assert len(downloads) == n
        expect(save).to_be_enabled()
        with page.expect_download() as pending:
            save.click()
        saved = pending.value
        assert saved.suggested_filename.endswith(".json")
        data = saved.path().read_bytes()
        assert b"private" not in data
        doc = json.loads(data.decode("utf-8"))
        assert set(doc) == {"events", "run_id", "incomplete"}
        assert doc["run_id"].strip() and doc["incomplete"] == (not done)
        observed = []
        times = []
        for event in doc["events"]:
            assert set(event) == {"graph", "frame", "at_ns", "source", "target", "index"}
            observed.append(tuple(event[key] for key in ("graph", "source", "target", "index", "frame")))
            times.append(event["at_ns"])
        assert observed == (edges if done else edges[:4]), observed
        assert all(type(t) is int and t >= 0 for t in times) and times == sorted(times)
        if cli.is_file():
            replay = json.loads(subprocess.check_output(
                [str(cli), "replay-transfers", str(saved.path()), "2"]))
            assert replay["run_id"] == doc["run_id"]
            assert replay["incomplete"] == doc["incomplete"]
            assert replay["at_ns"] == [(t - times[0]) // 2 for t in times]
            local = [row for row in replay["counts"] if row["graph"] == graph]
            assert [(row["index"], row["count"]) for row in local] == [
                (0, 2 if done else 1), (1, 2 if done else 1)]

        chooser.set_input_files(root / "examples/transfers.json")
        expect(rows).to_have_count(3)
        expect(save).to_be_disabled()
        expect(restore).to_be_enabled()
        restore.click()
        expect(rows).to_have_count(5 if done else 4)
        expect(save).to_be_enabled()
        with page.expect_download() as again:
            save.click()
        assert json.loads(again.value.path().read_bytes()) == doc
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        assert snapshot() == before
        return doc

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, 'private-project')", project)
        if not page.evaluate("dbg.open"):
            page.click("#debugToggle")
        button.click()
        expect(save).to_be_disabled()
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        page.click('#nodes [data-id="second"]')
        page.keyboard.press("F9")
        debug("Start", "paused")
        debug("Continue", "paused")
        assert page.evaluate("dbg.at.id") == "second"
        debug("Into", "paused")
        assert page.evaluate("dbg.at.frame") == 2
        partial = export(False)
        assert page.evaluate("!!dbg.worker && !result")
        debug("Continue", "done")
        assert page.evaluate("result.outputs") == {"out": 1284}
        complete = export(True)
        assert complete["run_id"] == partial["run_id"]
        assert complete["events"][:4] == partial["events"]
        assert page.evaluate("project") == project

    assert len(labels) == 2 and len(downloads) == 8
    # Worst case for the replay table: a distinct input slot per long ID.
    large = {"schema_version": 2, "layout": {}, "graph": {"nodes": [
        {"id": "n", "op": {"constant": 1}},
        {"id": "測定🌸" * 400, "op": "array", "inputs": ["n"] * 2200},
    ]}}
    page.evaluate("doc => load(doc, 'large')", large)
    page.click("#debugToggle")
    debug("Start", "paused")
    debug("Continue", "done")
    assert page.evaluate("dbg.transfersTruncated && dbg.transfers.length > 1900")
    expect(page.locator("#wires path.debugEdge")).to_have_count(page.evaluate("dbg.transfers.length"))
    expect(page.locator("#wires path.debugEdge title").first).to_contain_text("at least")
    expect(page.locator("#wires path[data-index='2199'] title")).to_have_count(0)
    button.click()
    expect(warning).to_be_visible()
    expect(rows).to_have_count(100)
    expect(save).to_be_enabled()
    assert not errors, errors
    browser.close()
    print("OK: ja/en debug transfers, partial + complete, order links, CLI, restore, IME")
