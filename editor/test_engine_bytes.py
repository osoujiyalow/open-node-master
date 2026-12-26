"""Run the same document in the bundled worker with and without native decoding."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True)
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    for fallback in (False, True):
        result = page.evaluate("""async fallback => {
            const prefix = fallback ? "Uint8Array.fromBase64 = undefined;\\n" : "";
            const url = URL.createObjectURL(new Blob([prefix, $("worker").textContent],
                {type:"text/javascript"}));
            const worker = new Worker(url);
            try {
                return await new Promise((resolve, reject) => {
                    worker.onerror = e => reject(Error(e.message));
                    worker.onmessage = e => resolve(e.data);
                    worker.postMessage({input:new TextEncoder().encode(str(examples.bilingual)).buffer,
                        lang:"ja", run:true});
                    setTimeout(() => reject(Error("Worker timeout")), 30000);
                });
            } finally {
                worker.terminate();
                URL.revokeObjectURL(url);
            }
        }""", fallback)
        assert result.get("outputs") == {"show_bytes": 12, "show_length": 4, "show_value": 42}, result
    browser.close()
    print("OK: standard and fallback worker decoding")
