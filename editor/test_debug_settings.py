"""DBG-012: separate debug profiles, strict imports and byte-identical .onm files."""
from copy import deepcopy
import json
import re
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
graph = {"id": "計測", "version": 1}
project = {
    "schema_version": 2, "layout": {},
    "graph": {"nodes": [
        {"id": "seed", "op": {"constant": 23}},
        {"id": "low", "op": {"constant": 3}},
        {"id": "prior", "op": {"call": graph}, "inputs": ["low"]},
        {"id": "measure", "op": {"call": graph}, "inputs": ["seed"], "after": ["prior"]},
        {"id": "out", "op": "display", "inputs": ["measure"]},
    ]},
    "subgraphs": [{**graph, "output": "double", "graph": {"nodes": [
        {"id": "x", "op": {"param": {"index": 0, "ty": "number"}}},
        {"id": "double", "op": "add", "inputs": ["x", "x"]},
    ]}}],
}
user_a, user_b = "担当者 A", "担当者 B"
document = "測定 / ガ.onm"
condition = "0 >= 11"
profile = {
    "version": 1, "user": user_a, "document": document,
    "breaks": [{"graph": graph, "id": "double", "condition": condition}],
    "probes": [{"graph": None, "id": "seed"}],
}


def encoded(obj):
    return json.dumps(obj, ensure_ascii=False).encode()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    labels = set()
    errors = []
    for lang in ("ja", "en"):
        page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
        page.set_default_timeout(20000)
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("dialog", lambda d: d.accept(condition) if d.type == "prompt" else d.accept())
        page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        page.evaluate("doc => load(doc, '試験')", project)
        dialog = page.locator("#debugSettings")
        user = dialog.locator("#debugUser")
        doc_id = dialog.locator("#debugDocument")
        bind = dialog.locator("#debugSwitch")
        save = dialog.locator("#debugExport")
        upload = dialog.locator("#debugImport")
        status = dialog.locator("#debugSettingsStatus")

        def snapshot():
            return page.evaluate("str([project, name, undo, redo, dirty])")

        def settings():
            return page.evaluate("str([dbg.identity, [...dbg.breaks], [...dbg.probes]])")

        def download(control):
            with page.expect_download() as pending:
                control.click()
            return pending.value.suggested_filename, pending.value.path().read_bytes()

        def export():
            filename, payload = download(save)
            assert filename == "debug.json"
            return json.loads(payload.decode("utf-8"))

        def switch(who, which):
            user.fill(who)
            doc_id.fill(which)
            expect(upload).to_be_disabled()
            expect(save).to_be_disabled()
            bind.click()
            expect(upload).to_be_enabled()
            expect(save).to_be_enabled()

        def load(data, missing=None):
            before = settings()
            upload.set_input_files({"name": "設定.json", "mimeType": "application/json",
                                    "buffer": data})
            expect(upload).to_be_enabled()
            if missing is None:
                expect(status).to_contain_text("設定エラー" if lang == "ja" else "Settings error")
                assert settings() == before
            else:
                expect(status).to_contain_text("読み込み完了" if lang == "ja" else "Imported")
                expect(status).to_contain_text(re.compile(rf"(?<!\d){missing}(?!\d)"))
            assert snapshot() == original

        def mark(name, kind):
            page.click(f'#nodes [data-id="{name}"]', button="right")
            page.click(f'#menu [data-action="{kind}"]')

        name, initial = download(page.locator("#save"))
        assert name.endswith(".onm")
        original = snapshot()
        mark("seed", "probe")
        page.select_option("#where", index=1)
        mark("double", "breakpoint")
        page.click('#watch-breakpoints [data-node="double"] [data-action="condition"]')
        page.select_option("#where", index=0)
        page.click("#debugSettingsOpen")
        expect(dialog).to_be_visible()
        labels.add(save.inner_text())
        expect(save).to_be_disabled()
        user.fill("　")
        doc_id.fill(document)
        expect(bind).to_be_disabled()
        switch(user_a, document)
        assert export() == profile
        assert snapshot() == original

        switch(user_b, document)
        assert page.evaluate("[dbg.breaks.size, dbg.probes.size]") == [0, 0]
        load(encoded(profile))
        assert export() == {**profile, "user": user_b, "breaks": [], "probes": []}
        switch(user_a, "測定 / カ\u3099.onm")
        load(encoded(profile))
        switch(user_a, document)
        assert page.evaluate("[dbg.breaks.size, dbg.probes.size]") == [0, 0]
        load(encoded(profile), 0)
        assert export() == profile

        invalid = deepcopy(profile)
        invalid["probes"] = []
        invalid["breaks"][0]["condition"] = "window.injected = true"
        load(encoded(invalid))
        assert not page.evaluate("!!window.injected")
        load(b"{")
        load(encoded(profile).replace(b'"version": 1', b'"version": 1,"version": 1', 1))
        assert export() == profile

        obsolete = deepcopy(profile)
        obsolete["breaks"].append({"id": "deleted", "graph": None})
        obsolete["probes"].append({"id": "double", "graph": {**graph, "version": 2}})
        load(encoded(obsolete), 2)
        assert export() == profile
        page.click("#debugSettingsClose")
        expect(dialog).not_to_be_visible()
        assert snapshot() == original
        assert download(page.locator("#save")) == (name, initial)

        # Validate the restored condition in the actual debugger, not only its text.
        if not page.evaluate("dbg.open"):
            page.click("#debugToggle")
        for action, state in [("Start", "paused"), ("Continue", "paused"), ("Continue", "done")]:
            page.click("#debug" + action)
            page.wait_for_function("dbg.state !== 'running'")
            assert page.evaluate("dbg.state") == state, page.evaluate("dbg.error")
            if action == "Continue" and state == "paused":
                assert page.evaluate("[dbg.at.graph, dbg.at.id]") == [graph, "double"]
                assert page.evaluate("dbg.at.inputs") == [23, 23]
                assert page.evaluate("dbg.probes.has(debugKey(null, 'seed'))")
                assert not page.evaluate("dbg.error")
        assert page.evaluate("result.outputs") == {"out": 46}
        assert snapshot() == original
        page.click("#debugSettingsOpen")
        user.evaluate(r"""e => {e.value="A\u0000B";e.dispatchEvent(new Event("input"))}""")
        expect(bind).to_be_disabled()
        assert page.evaluate("dbg.identity.user") == user_a
        switch(user_b, document)
        assert page.evaluate("!result && !dbg.calls.length && !dbg.values.size && !dbg.transfers.length")
        page.click("#debugSettingsClose")
        page.locator("#debugSettingsOpen").focus()
        page.keyboard.press("Delete")
        assert snapshot() == original
        page.close()
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en user/document IDs, import isolation, missing targets, debugger and exact .onm")
