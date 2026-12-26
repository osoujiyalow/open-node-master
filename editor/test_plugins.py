"""Offline extension registry, graph packaging and embedded snapshot integration."""
import json
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1360, "height": 820})
    page.set_default_timeout(20000)
    expect.set_options(timeout=20000)
    errors, requests = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: requests.append(r.url))
    page.on("dialog", lambda d: d.accept() if d.type == "confirm" else d.dismiss())
    # Isolate local storage and observe execution requests to the actual WASM worker.
    page.add_init_script("""
        window.runRequests = 0;
        const send = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (data, ...args) {
            if (data.run || data.debug) window.runRequests++;
            return send.call(this, data, ...args);
        };
    """)
    url = "https://onm.test/editor"
    page.route(url, lambda route: route.fulfill(
        body=html.read_bytes(), content_type="text/html; charset=utf-8",
    ))
    page.goto(url, timeout=60000)
    dialog = page.locator("#pluginsDialog")
    register = page.locator("#pluginRegister")
    toggle = page.locator("#pluginCatalog .plugin-toggle")
    insert = page.locator("#pluginCatalog .plugin-insert")

    def upload(selector, name, raw):
        page.set_input_files(selector, {"name": name, "mimeType": "application/json", "buffer": raw})

    def download(selector):
        with page.expect_download() as event:
            page.click(selector)
        file = event.value
        return file.suggested_filename, file.path().read_bytes()

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert not page.query_selector("#report.error"), page.inner_text("#report")
        return page.evaluate("result.outputs")

    def snapshot():
        return page.evaluate("str(project)")

    # Packaging exports only the selected subgraph and its transitive closure.
    page.select_option("#example", label="warmup")
    original = snapshot()
    page.click("#pluginsOpen")
    expect(dialog).to_be_visible()
    title_ja = page.inner_text("#pluginsTitle")
    page.select_option("#pluginDefinition", value="1")
    page.fill("#pluginId", "lab.heating")
    page.click("#pluginCreate")
    expect(page.locator("#pluginPreview")).to_contain_text("lab.heating")
    filename, encoded = download("#pluginDownload")
    package = json.loads(encoded)
    assert filename.endswith(".onmp")
    assert package["id"] == "lab.heating"
    assert package["entry"] == {"id": "heat", "version": 1}
    assert package["project"]["graph"]["nodes"] == []
    assert package["project"]["layout"] == {}
    assert {d["id"] for d in package["project"]["subgraphs"]} == {"heat", "approach", "setpoint"}
    assert snapshot() == original and not toggle.count()
    page.click("#pluginsClose")

    page.select_option("#example", index=1)
    page.click("#lang")
    page.click("#pluginsOpen")
    assert page.inner_text("#pluginsTitle") != title_ja
    original = snapshot()
    page.click("#pluginSample")
    expect(page.locator("#pluginPreview")).to_contain_text("lab.gain")
    filename, sample = download("#pluginDownload")
    assert filename.endswith(".onmp")
    package = json.loads(sample)
    assert package["permissions"] == ["pure"]
    assert not toggle.count()

    # Reject unexpected device access, and never register the stale preview.
    package["permissions"].append("device")
    upload("#pluginFile", "invalid.onmp", json.dumps(package).encode())
    expect(page.locator("#pluginError")).to_be_visible()
    expect(register).to_be_disabled()
    assert not toggle.count() and snapshot() == original

    upload("#pluginFile", "増幅.onmp", sample)
    expect(register).to_be_enabled()
    register.click()
    expect(toggle).to_have_count(1)
    register.click()
    expect(page.locator("#pluginError")).to_be_visible()
    expect(toggle).to_have_count(1)
    expect(toggle).to_have_attribute("aria-pressed", "false")
    expect(insert).to_be_disabled()
    assert snapshot() == original
    toggle.click()
    expect(insert).to_be_enabled()
    toggle.click()
    expect(insert).to_be_disabled()
    toggle.click()
    expect(toggle).to_have_attribute("aria-pressed", "true")
    assert snapshot() == original

    # The registry survives a project change, but permission does not.
    page.click("#pluginsClose")
    page.select_option("#example", label="temperature")
    page.click("#pluginsOpen")
    expect(toggle).to_have_attribute("aria-pressed", "false")
    expect(insert).to_be_disabled()
    page.click("#pluginsClose")
    page.select_option("#example", index=1)
    page.click("#pluginsOpen")
    toggle.click()
    expect(insert).to_be_enabled()
    args = page.locator("#pluginCatalog .plugin-args")
    # A failed typed argument check must not leave partial nodes or definitions.
    before = snapshot()
    args.fill("[true]")
    insert.click()
    expect(page.locator("#pluginError")).to_be_visible()
    assert snapshot() == before
    args.fill("[20]")
    insert.click()
    page.wait_for_function("project.graph.nodes.some(n => n.op.call)")
    assert page.evaluate("dirty && !job && result === null && runRequests === 0")
    embedded = snapshot()
    doc = json.loads(embedded)
    nodes = {n["id"]: n for n in doc["graph"]["nodes"]}
    call = nodes["call"]
    assert call["op"]["call"]["id"].startswith("sdk:lab.gain@1:")
    assert nodes["result"]["inputs"] == [call["id"]]
    assert nodes["result"]["op"] == "display"
    assert nodes[call["inputs"][0]]["op"] == {"constant": 20}
    assert any(
        {"id": d["id"], "version": d["version"]} == call["op"]["call"]
        for d in doc["subgraphs"]
    )
    page.click("#pluginsClose")
    expected = {"result": 42}
    assert run() == expected

    # Removing an extension must not delete work already embedded in a project.
    page.click("#pluginsOpen")
    page.click("#pluginCatalog .plugin-remove")
    expect(toggle).to_have_count(0)
    assert snapshot() == embedded
    assert page.evaluate("window.runRequests === 1")
    page.click("#pluginsClose")
    assert run() == expected
    filename, saved = download("#save")
    assert filename.endswith(".onm")
    page.select_option("#example", index=1)
    upload("#file", "snapshot.onm", saved)
    page.wait_for_function("name === 'snapshot' && !job")
    assert run() == expected
    assert page.evaluate("runRequests === 3")
    assert not [r for r in requests if r != url and r.startswith(("http:", "https:"))]
    assert not errors, errors
    print("OK: offline package export, permissions, registration, embedded snapshot, save/reopen")
    browser.close()
