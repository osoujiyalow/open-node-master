"""Export timing profiles from completed normal and debug executions without reruns."""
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


def expected_profile(run_id, result):
    metrics = {"run": [result["ns"]]}
    for item in result["trace"]:
        metrics.setdefault("path " + item["id"], []).append(item["ns"])
    return {"profiles": [{"run_id": run_id, "metric": metric, "unit": "ns", "samples": samples}
                         for metric, samples in metrics.items()], "tests": []}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.evaluate("""() => {
        window.runs = 0;
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(msg, ...args) {
            if (msg?.run || msg?.debug) ++window.runs;
            return post.call(this, msg, ...args);
        };
    }""")
    button = page.locator("#reportOpen")
    dialog = page.locator("#reportDialog")
    save = dialog.locator("#reportSave")
    restore = dialog.locator("#reportRestore")
    status = dialog.locator("#reportStatus")
    select = dialog.locator("#reportRun")
    verdict = dialog.locator("#reportVerdict")
    rows = dialog.locator("#reportMeasurements tr")

    def snapshot():
        return page.evaluate("str([project, name, dirty, undo, redo, scope, result, dbg.state, window.runs])")

    def close(before):
        dialog.locator("#reportClose").click()
        expect(dialog).not_to_be_visible()
        assert snapshot() == before

    def unavailable():
        before = snapshot()
        button.click()
        expect(dialog).to_be_visible()
        expect(save).to_be_disabled()
        expect(restore).to_be_disabled()
        close(before)

    def download():
        with page.expect_download() as pending:
            save.click()
        item = pending.value
        assert item.suggested_filename == "run-profile.json"
        payload = item.path().read_bytes()
        assert b"private" not in payload
        return json.loads(payload.decode("utf-8")), item.path()

    def profile(prefix):
        before = snapshot()
        run_id, result = page.evaluate("[mirrorSessions.get(result), result]")
        assert run_id.startswith(prefix) and run_id not in seen
        seen.add(run_id)
        assert result["outputs"] == {"completed": 3, "final": 5, "history": [3, 4, 5]}
        expected = expected_profile(run_id, result)
        assert any(p["metric"] == "path loop[2]/step@1/next" for p in expected["profiles"])
        button.click()
        expect(status).to_have_attribute("data-state", "ready")
        expect(select).to_have_value(run_id)
        expect(verdict).to_have_attribute("data-state", "untested")
        expect(dialog.locator("#reportTests tr")).to_have_count(0)
        expect(save).to_be_enabled()
        captions.add((save.inner_text(), restore.inner_text()))
        payload, path = download()
        assert payload == expected
        rendered = rows.evaluate_all("rs => rs.map(r => Array.from(r.cells, c => c.textContent))")
        assert len(rendered) == len(expected["profiles"])
        for cells, p in zip(rendered, sorted(expected["profiles"], key=lambda m: m["metric"])):
            samples = p["samples"]
            assert cells[:4] == [p["metric"], "ns", str(len(samples)), "0"]
            assert float(cells[4]) == sum(samples) / len(samples)
        if cli.is_file():
            report, = json.loads(subprocess.check_output([str(cli), "report", str(path)]))
            assert report["run_id"] == run_id
            assert report["tests"] == [] and report["passed"] is None
            assert report["measurements"] == [
                {"metric": item[0], "unit": item[1], "valid": int(item[2]), "missing": int(item[3]),
                 "mean": float(item[4])} for item in rendered]

        dialog.locator("#reportFile").set_input_files(root / "examples/report.json")
        expect(select).to_have_value("試験A")
        expect(restore).to_be_enabled()
        expect(save).to_be_disabled()
        page.dispatch_event("#search", "compositionstart")
        restore.click()
        expect(select).to_have_value("試験A")
        page.dispatch_event("#search", "compositionend")
        restore.click()
        expect(select).to_have_value(run_id)
        expect(status).to_have_attribute("data-state", "ready")
        assert download()[0] == expected
        close(before)

    captions, seen = set(), set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("""() => {
            const doc = structuredClone(examples.early_exit);
            doc.graph.nodes.find(n => n.id === "count").label = "private-label";
            doc.graph.nodes.push({id:"confidential",op:{constant:"private-value"}});
            load(doc, "private-project");
        }""")
        unavailable()
        page.click("#run")
        page.wait_for_function("!job")
        profile("R")
        page.click("#debugToggle")
        page.click("#debugStart")
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == "paused"
        page.click("#debugContinue")
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state") == "done", page.evaluate("dbg.error")
        profile("D")
        # A validation-only result must not expose an earlier run profile.
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid")
        unavailable()

    assert len(captions) == 2 and len(seen) == 4
    assert page.evaluate("window.runs") == 4
    page.evaluate("""() => {
        const doc = structuredClone(examples.early_exit);
        doc.graph.nodes.push({id:"loop[2]/step@1/next",op:{constant:98}});
        load(doc,"collision");
    }""")
    page.click("#run")
    page.wait_for_function("!job")
    button.click()
    expect(save).to_be_enabled()
    payload, _ = download()
    same = [p for p in payload["profiles"] if p["metric"].endswith("path loop[2]/step@1/next")]
    assert len(same) == 2 and same[0]["metric"] != same[1]["metric"]
    assert all(len(p["samples"]) == 1 for p in same)
    assert page.evaluate("window.runs") == 5
    assert not errors, errors
    browser.close()
    print("OK: ja/en live run+debug timing, exact .json, CLI report, restore, no rerun")
