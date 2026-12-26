"""Exercise the state dialog with the actual offline WASM worker."""
import json
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML
plan = json.loads((root / "examples/state/steps.json").read_text(encoding="utf8"))

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1360, "height": 820})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)
    page.evaluate("""() => {
        window.stateRequests = 0;
        const send = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(data, ...args) {
            if (data.conversion?.state) window.stateRequests++;
            return send.call(this, data, ...args);
        };
    }""")
    page.select_option("#example", label="accumulator")
    before = page.evaluate("str(project)")
    page.click("#stateOpen")
    expect(page.locator("#stateTitle")).to_have_text("状態保持サブグラフ")
    expect(page.locator("#stateGraph option:checked")).to_have_text("積算 @1")
    page.fill("#stateInstance", "測定Ａあ😀")
    steps = page.locator("#stateSteps > div")
    for i, step in enumerate(plan["steps"]):
        if i >= steps.count():
            page.click("#stateAdd")
        row = steps.nth(i)
        row.locator("select").select_option(step["op"])
        if "args" in step:
            row.locator("input").fill(json.dumps(step["args"]))
    assert page.evaluate("window.stateRequests") == 0
    page.click("#stateRun")
    table = page.locator("#stateTable")
    expect(table).to_be_visible(timeout=15000)
    results = page.locator("#stateResults")
    assert results.locator("td:nth-child(3)").all_text_contents() == list("1234455")
    assert results.locator("td:nth-child(5)").all_text_contents() == ["10", "12", "13", "13", "13", "0", "0"]
    assert results.locator("[data-event]").count() == 4

    # Invalid JSON stays local. A graph type error comes from the worker.
    steps.first.locator("input").fill("10")
    expect(table).to_be_hidden()
    page.click("#stateRun")
    expect(page.locator("#stateError")).to_contain_text("JSON")
    assert page.evaluate("window.stateRequests") == 1
    steps.first.locator("input").fill("[false]")
    page.click("#stateRun")
    expect(page.locator("#stateError")).to_contain_text("steps[0]", timeout=15000)
    expect(table).to_be_hidden()
    page.click("#stateClose")
    assert page.evaluate("str(project)") == before

    page.click("#lang")
    expect(page.locator("#stateOpen")).to_have_accessible_name("State")
    page.click("#stateOpen")
    expect(page.locator("#stateTitle")).to_have_text("Stateful subgraph")
    page.fill("#stateInitial", "42")
    steps.last.locator("button").click()
    page.click("#stateRun")
    expect(table).to_be_visible(timeout=15000)
    assert results.locator("td:nth-child(5)").all_text_contents() == ["42", "43"]
    page.click("#stateClose")
    page.select_option("#example", label="＋ New")
    page.click("#stateOpen")
    expect(page.locator("#stateStatus")).to_contain_text("No subgraphs")
    expect(page.locator("#stateRun")).to_be_hidden()
    assert page.evaluate("window.stateRequests") == 3
    page.click("#stateClose")
    for label in ["Feedback", "フィードバック"]:
        page.select_option("#example", label="accumulator")
        page.click("#stateOpen")
        page.fill("#stateInitial", "5")
        for i, sample in enumerate([10, 10, 20]):
            row = steps.nth(i)
            row.locator("select").select_option(label=label)
            expect(row.locator("input")).to_have_value("[5]")
            row.locator("input").fill(json.dumps([sample]))
        for _ in range(2):
            page.click("#stateRun")
            expect(table).to_be_visible(timeout=15000)
            assert results.locator("td:nth-child(5)").all_text_contents() == ["10", "10", "20"]
            assert results.locator("td:nth-child(6)").all_text_contents() == ["5", "10", "10"]
            assert results.locator("[data-event]").count() == 2
        page.click("#stateClose")
        page.click("#lang")
    assert not errors, errors
    browser.close()
print("Offline state dialog passed")
