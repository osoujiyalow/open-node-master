"""Check multi-error reporting through the offline editor's WASI worker."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def divide(node_id):
    return {"id": node_id, "op": "divide", "inputs": ["zero", "zero"]}


def body(graph_id):
    return {
        "id": graph_id, "version": 1, "output": "失敗",
        "graph": {"nodes": [
            {"id": "zero", "op": {"param": {"index": 0, "ty": "number"}}},
            divide("失敗"),
        ]},
    }


zero = {"id": "zero", "op": {"constant": 0}}
# Deliberately oppose lexical order. HTML-looking IDs must remain visible text.
parallel = {"graph": {"nodes": [zero, divide("z測定<b>"), divide("a表示")]}}
sequence = {
    "graph": {"nodes": [
        zero,
        {"id": "run", "op": {"sequence": {
            "steps": [{"id": "測定", "version": 1}],
            "cleanup": {"id": "解放", "version": 1},
        }}, "inputs": ["zero"]},
    ]},
    "subgraphs": [body("測定"), body("解放")],
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 900})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    report = page.locator("#report")

    for lang, primary, related in [("ja", "主原因", "関連原因"), ("en", "Primary", "Related")]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        for project, first, second in [
            (parallel, "a表示", "z測定<b>"),
            (sequence, "run[0]/測定@1/失敗", "run[cleanup]/解放@1/失敗"),
        ]:
            page.evaluate("p => load(p, '診断')", project)
            page.click("#run")
            page.wait_for_function("!job")
            text = report.inner_text()
            assert page.locator("#report.error").count() and page.evaluate("result === null"), text
            assert report.evaluate("r => r.childElementCount === 0"), text
            lines = text.strip().splitlines()
            assert len(lines) == 2, text
            for line, role, node_id in zip(lines, (primary, related), (first, second)):
                assert role in line and "[DIV_ZERO]" in line and f'"{node_id}"' in line, text
        # A new successful run must clear both failures.
        page.select_option("#example", label="warmup")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result.outputs.reading_c") == [27.5, 0.5]
        assert "DIV_ZERO" not in report.inner_text()
    assert not errors, errors
    browser.close()
print("OK: bilingual parallel and cleanup diagnostics, safe IDs and successful rerun")
