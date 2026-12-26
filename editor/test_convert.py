"""Offline conversion dialog integration tests. Never execute imported or emitted code."""
import re
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1360, "height": 820})
    page.set_default_timeout(20000)
    errors, requests, prompts = [], [], []
    discard = False

    def confirm(dialog):
        prompts.append(dialog.type)
        if dialog.type == "confirm" and discard:
            dialog.accept()
        else:
            dialog.dismiss()

    page.on("dialog", confirm)
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("request", lambda req: requests.append(req.url))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    # Observe requests to the real WASM worker without replacing the converter.
    page.evaluate("""() => {
        window.runRequests = 0;
        const send = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(data, ...args) {
            if (data.run || data.debug) window.runRequests++;
            return send.call(this, data, ...args);
        };
    }""")

    source = page.locator("#convertSource")
    output = page.locator("#convertOutput")
    language = page.locator("#convertLanguage")
    error = page.locator("#convertError")
    manifest = page.locator("#convertManifest")
    dialog = page.locator("#convertDialog")

    def no_preview():
        assert not output.input_value()
        assert page.is_disabled("#convertDownload")

    def snapshot():
        return page.evaluate("str([project, name, dirty, result])")

    def unsupported(action):
        before = snapshot()
        prompt_count = len(prompts)
        page.click(action)
        page.wait_for_function("document.getElementById('convertError').textContent.trim()")
        assert error.is_visible() and snapshot() == before
        assert len(prompts) == prompt_count
        no_preview()

    page.click("#convertOpen")
    assert dialog.is_visible()
    ja_title = page.inner_text("#convertTitle")
    assert re.search(r"[一-龯]", ja_title)
    # The default graph contains strings and cases outside the arithmetic subset.
    unsupported("#convertExport")
    for lang, ext, signature, bad_source in [
        ("python", ".py", r"\bdef\s+\w+\s*\(", "import os\ndef load():\n    return os.getcwd()\n"),
        ("rust", ".rs", r"\bfn\s+\w+\s*\(", 'fn load() { println!("unexpected"); }'),
    ]:
        if lang == "rust":
            page.click("#convertClose")
            page.click("#lang")
            page.click("#convertOpen")
            assert page.evaluate("document.documentElement.lang") == "en"
            assert page.inner_text("#convertTitle") != ja_title
        language.select_option(lang)
        page.click("#convertExample")
        sample = source.input_value()
        assert re.search(signature, sample)
        no_preview()

        if lang == "rust":
            # Keep the unsaved Python project when replacement is declined.
            before = snapshot()
            page.click("#convertImport")
            page.wait_for_function("document.getElementById('convertImport').disabled === false")
            assert prompts == ["confirm"] and snapshot() == before
            discard = True

        page.click("#convertImport")
        page.wait_for_function("""() => document.getElementById('convertManifest').textContent.trim()
                                    || document.getElementById('convertError').textContent""")
        assert not error.inner_text().strip(), error.inner_text()
        assert dialog.is_visible() and lang.title() in manifest.inner_text()
        assert "ONM v2" in manifest.inner_text()
        assert page.evaluate("dirty && result === null && project.schema_version === 2")
        assert page.evaluate("project.graph.nodes.some(node => node.op === 'display')")
        before = snapshot()
        page.click("#convertExport")
        page.wait_for_function("""() => document.getElementById('convertOutput').value
                                    || document.getElementById('convertError').textContent""")
        assert not error.inner_text().strip(), error.inner_text()
        emitted = output.input_value()
        assert re.search(signature, emitted), emitted
        assert output.evaluate("box => box.readOnly")
        assert lang.title() in manifest.inner_text() and snapshot() == before
        with page.expect_download() as event:
            page.click("#convertDownload")
        download = event.value
        assert download.suggested_filename.endswith(ext)
        assert download.path().read_bytes() == emitted.encode()

        other = "rust" if lang == "python" else "python"
        if lang == "python":
            language.select_option(other)
            no_preview()
            language.select_option(lang)
        source.fill(bad_source)
        no_preview()
        unsupported("#convertImport")
        assert source.input_value() == bad_source
        language.select_option(other)
        page.set_input_files("#convertFile", {
            "name": "測定" + ext, "mimeType": "text/plain", "buffer": sample.encode(),
        })
        page.wait_for_function(
            "expected => document.getElementById('convertSource').value === expected", arg=sample,
        )
        assert language.input_value() == lang and snapshot() == before
        no_preview()
        page.set_input_files("#convertFile", {
            "name": "bad" + ext, "mimeType": "text/plain", "buffer": bytes([255]),
        })
        page.wait_for_function("document.getElementById('convertError').textContent.includes('UTF-8')")
        assert source.input_value() == sample and snapshot() == before

    # Count UTF-8 bytes, not JavaScript string length.
    source.fill("測" * 22000)
    unsupported("#convertImport")
    assert "64 KiB" in error.inner_text()
    assert prompts == ["confirm", "confirm"], prompts
    page.click("#convertClose")
    assert not dialog.is_visible()
    assert page.evaluate("runRequests === 0 && !job && result === null")
    assert not [url for url in requests if url.startswith(("https:", "http:"))]
    assert not errors, errors
    browser.close()
    print("OK: offline Python/Rust import, export, files, rejection, dirty guard, no graph run")
