"""Offline pipeline controls, latest preview, timeout, and project round trip."""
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
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf8"), timeout=60000)

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        return page.evaluate("result?.outputs")

    def configure(**fields):
        for key, value in fields.items():
            page.fill("#pipe_" + key, str(value))
        page.click("#panel .primary")

    page.select_option("#example", label="pipeline")
    outputs = run()
    assert outputs, page.inner_text("#report")
    assert outputs["recorded"] == list(range(6))
    assert outputs["preview"] == [2, 5]
    assert outputs["versions"] == [3, 6]
    assert page.evaluate("typeOf(current(), 'pipe')") == "array"

    tap = page.evaluate("nodes().find(n => n.op.stream_tap?.field === 'latest').id")
    assert page.evaluate("id => typeOf(current(), id)", tap) == "array"
    before = page.evaluate("project")
    page.evaluate("id => connect(node(id), 0, '')", tap)
    assert page.evaluate("id => node(id).inputs", tap) == []
    page.click("#undo")
    assert page.evaluate("project") == before
    page.click(f'[data-id="{tap}"]')
    page.select_option("#tapField", value="versions")
    page.click("#panel .primary")
    assert run()["preview"] == [3, 6]
    page.select_option("#tapField", value="latest")
    page.click("#panel .primary")

    page.click('[data-id="pipe"]', button="right")
    page.click('#menu [data-action="extract"]')
    assert "一緒" in page.inner_text("#report.error")
    assert page.evaluate("defs().length") == 0

    page.click('[data-id="pipe"]')
    assert "キュー容量" in page.inner_text("#panel")
    configure(capacity=0)
    assert "65536" in page.inner_text("#report.error")
    assert page.evaluate("node('pipe').op.pipeline.capacity") == 2
    configure(capacity=2, display_every=0)
    muted = run()
    assert muted["preview"] == muted["versions"] == []
    assert muted["recorded"] == outputs["recorded"]

    page.click("#lang")
    assert "Queue capacity" in page.inner_text("#panel")
    configure(capacity=1, period_ms=1, service_ms=10, timeout_ms=0)
    assert not run()
    assert "TIMEOUT" in page.inner_text("#report.error")
    configure(timeout_ms=20, display_every=4)
    resumed = run()
    assert resumed["recorded"] == outputs["recorded"]
    assert resumed["preview"] == [3, 5] and resumed["versions"] == [4, 6]

    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    graph = json.loads(data)["graph"]
    assert next(n for n in graph["nodes"] if n["id"] == "pipe")["op"]["pipeline"]["display_every"] == 4
    page.select_option("#example", label="bilingual")
    page.set_input_files("#file", {"name": "同期.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '同期'")
    assert run() == resumed
    assert not errors, errors
    browser.close()
    print("OK: pipeline FIFO, monitor, timeout, restart, extraction guard, save and reopen")
