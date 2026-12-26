"""DBG-011. Capture actual WASI frames and inspect independent imported histories."""
from pathlib import Path
import re
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
html = DEFAULT_HTML
history = root / "examples/call_history.json"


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
    chooser = dialog.locator("#callsFile")

    def snapshot():
        return page.evaluate("str([project, name, scope, dirty, undo, redo])")

    def open_history():
        page.click("#callsOpen")
        dialog.wait_for()
        assert dialog.evaluate("el => el.matches(':modal')")

    def close_history():
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")
        assert snapshot() == before

    def records(ids):
        expect(rows).to_have_count(len(ids))
        assert rows.evaluate_all("rs => rs.map(r => r.dataset.callId)") == [str(i) for i in ids]
        cells = [row.locator("td").all_inner_texts() for row in rows.all()]
        for call_id, row in zip(ids, cells):
            assert len(row) == 5 and str(call_id) in row[0] and row[4].strip(), row
        return cells

    def linked(cell, expected):
        assert re.findall(r"[0-9]+", cell) == [str(expected)], cell

    statuses = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("() => load(examples.typed_call, '計測 / Measure')")
        before = snapshot()
        page.click("#debugToggle")
        page.click("#debugStart")
        page.wait_for_function("dbg.state === 'paused'")
        assert page.evaluate("dbg.at.frame === 0 && dbg.at.id === 'seed'")
        open_history()
        paused = records([0])
        close_history()
        assert page.evaluate("dbg.state === 'paused' && !!dbg.worker && !result")

        page.click("#debugContinue")
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state === 'done' && !!result"), page.evaluate("dbg.error")
        output = page.evaluate("str(result.outputs)")
        open_history()
        live = records([0, 1])
        assert "計測" in live[1][1] and "1" in live[1][1], live
        linked(live[1][2], 0)
        assert live[0][4] == live[1][4] != paused[0][4]
        statuses.add(live[0][4])

        chooser.set_input_files(history)
        imported = records([1, 2, 3, 4])
        for index, (graph, version) in enumerate([("収録", "1"), ("表示", "2"), ("保存", "1")], 1):
            assert graph in imported[index][1] and version in imported[index][1], imported
        linked(imported[1][2], 1)
        linked(imported[2][2], 1)
        linked(imported[2][3], 2)
        linked(imported[3][2], 99)
        assert "?" in imported[3][2] and "?" not in imported[2][2]
        linked(imported[3][3], 2)
        assert imported[0][4] == imported[1][4] == live[0][4]
        assert len({row[4] for row in imported}) == 3, imported
        page.click("#callsRestore")
        assert records([0, 1]) == live
        largest = 2**64 - 1
        chooser.set_input_files({
            "name": "exact.json", "mimeType": "application/json",
            "buffer": b'[{"start":{"id":18446744073709551615}}]',
        })
        assert records([largest])[0][0] == str(largest)
        close_history()

        # The loaded file is a temporary view. Reopening shows live records.
        open_history()
        assert records([0, 1]) == live
        close_history()
        assert page.evaluate("dbg.state === 'done' && !dbg.worker")
        assert page.evaluate("str(result.outputs)") == output

    assert len(statuses) == 2, statuses
    assert not errors, errors
    browser.close()
    print("OK: ja/en paused main, completed child, imported missing parent and async origin, live history retained")
