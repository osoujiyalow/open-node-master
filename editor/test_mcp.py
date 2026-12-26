"""Exercise the MCP configuration generator offline, without launching a server."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = DEFAULT_HTML
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1400, "height": 880})
    page.set_default_timeout(10000)
    errors = []
    requests = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda req: requests.append(req.url))
    # Never touch the user's clipboard.
    page.add_init_script("""Object.defineProperty(navigator, 'clipboard', {
      value: {writeText: async text => { window.copied = text; }}
    })""")
    url = "https://onm.test/editor"
    page.route(url, lambda r: r.fulfill(body=html.read_bytes(), content_type="text/html; charset=utf-8"))
    page.goto(url, timeout=60000)
    original = page.evaluate("str(project)")
    config = page.locator("#mcpConfig")
    dialog = page.locator("#mcpDialog")

    def generate(command, args):
        page.click("#mcpGenerate")
        assert not page.inner_text("#mcpError").strip()
        data = json.loads(config.input_value())
        assert data == {"mcpServers": {"onm": {"command": command, "args": args}}}, data
        assert page.is_enabled("#mcpCopy")

    def invalid():
        page.click("#mcpGenerate")
        assert page.is_visible("#mcpError") and page.inner_text("#mcpError").strip()
        assert not config.input_value() and page.is_disabled("#mcpCopy")

    page.click("#mcpOpen")
    assert dialog.is_visible() and "設定" in page.inner_text("#mcpTitle")
    assert not config.input_value()
    assert all(not page.is_checked("#mcp" + action) for action in ("Read", "Edit", "Run"))
    assert page.is_disabled("#mcpOutput")
    assert page.input_value("#mcpTTL") == "300"

    # The binary and file names are separate JSON strings, even with spaces or quotes.
    binary = "/opt/ONM Tools/onm-mcp"
    source = '/測定データ/検査 "A".onm'
    page.fill("#mcpBinary", binary)
    page.fill("#mcpProject", source)
    generate(binary, ["--project", source, "--ttl-seconds", "300", "--lang", "ja"])
    page.check("#mcpRead")
    generate(binary, ["--project", source, "--read", "--ttl-seconds", "300", "--lang", "ja"])
    page.click("#mcpCopy")
    page.wait_for_function("window.copied === document.getElementById('mcpConfig').value")

    # Changes must invalidate the previous grant before the next generation.
    page.uncheck("#mcpRead")
    assert not config.input_value() and page.is_disabled("#mcpCopy")
    page.check("#mcpRun")
    page.fill("#mcpTTL", "1")
    generate(binary, ["--project", source, "--run-revision", "0",
                      "--ttl-seconds", "1", "--lang", "ja"])
    for ttl in ("0", "3601", "1.5"):
        page.fill("#mcpTTL", ttl)
        invalid()
    page.fill("#mcpTTL", "3600")
    page.fill("#mcpBinary", "onm-mcp")
    invalid()
    page.fill("#mcpBinary", binary)
    page.fill("#mcpProject", "relative.onm")
    invalid()

    page.click("#mcpClose")
    assert not dialog.is_visible()
    page.click("#lang")
    page.click("#mcpOpen")
    assert "settings" in page.inner_text("#mcpTitle").lower()
    assert page.is_checked("#mcpRun")
    binary = r"C:\ONM Tools\onm-mcp.exe"
    source = r"C:\実験 A\source.onm"
    output = r"C:\実験 A\export.onm"
    page.fill("#mcpBinary", binary)
    page.fill("#mcpProject", source)
    page.check("#mcpRead")
    page.check("#mcpEdit")
    assert page.is_enabled("#mcpOutput")
    page.fill("#mcpOutput", "output.onm")
    invalid()
    page.fill("#mcpOutput", source)
    invalid()
    page.fill("#mcpOutput", output)
    generate(binary, ["--project", source, "--read", "--edit", "--run-revision", "0",
                      "--ttl-seconds", "3600", "--output", output, "--lang", "en"])
    page.uncheck("#mcpEdit")
    assert page.is_disabled("#mcpOutput") and not config.input_value()
    generate(binary, ["--project", source, "--read", "--run-revision", "0",
                      "--ttl-seconds", "3600", "--lang", "en"])
    page.evaluate("() => { navigator.clipboard.writeText = async () => { throw Error('denied'); }; }")
    page.click("#mcpCopy")
    page.wait_for_function("""() => {
        const box = document.getElementById("mcpConfig");
        return box.selectionStart === 0 && box.selectionEnd === box.value.length && box.value.length;
    }""")
    page.click("#mcpClose")
    assert page.evaluate("str(project)") == original
    assert not [r for r in requests if r != url and r.startswith(("http:", "https:"))]
    assert not errors, errors
    print("OK: offline MCP config, Japanese/English, paths, grants, TTL, clipboard")
    browser.close()
