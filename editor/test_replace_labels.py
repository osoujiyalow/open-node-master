"""IDE-008. Select individual preview rows without touching stable IDs or operations."""
from copy import deepcopy
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "$STEP1", "label": "$STEP1 AB CF $STEP10 / $STEP1 test", "op": {"constant": "$STEP1"}},
        {"id": "output", "label": "結果 / Result", "op": "display", "inputs": ["$STEP1"]},
    ]},
    "subgraphs": [{"id": "内部", "version": 1, "output": "v",
                   "graph": {"nodes": [{"id": "v", "label": "単独", "op": {"constant": 0}}]}}],
    "layout": {"annotations": {"main": [{"id": "note", "text": "$STEP1 記録 / $STEP1 note",
                                         "x": 15, "y": 25}]}, "keep": "$STEP1"},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    page.evaluate(r"""doc => {
        const locales = new Set(["ja","en","shared"]);
        const docs = [structuredClone(doc), structuredClone(doc)];
        for (const d of docs) d.layout.annotations = {};
        const original = JSON.stringify(docs);
        const rows = planLabels(docs, "$STEP1", "XX", "whole", locales);
        if (rows.length !== 4 || !rows.every(r => r.id === "$STEP1" && r.kind === "label"))
            throw Error("Expected four bilingual labels across two files");
        const chosen = rows.filter(r => r.documentIndex === 1 && r.locale === "ja");
        const expected = structuredClone(docs);
        expected[1].graph.nodes[0].label = "XX AB CF $STEP10 / $STEP1 test";
        const updated = applyLabels(docs, chosen);
        if (JSON.stringify(updated) !== JSON.stringify(expected) || JSON.stringify(docs) !== original)
            throw Error("A non-selected field, ID or source document changed");
        const rejects = fn => {
            try { fn(); } catch { return; }
            throw Error("An invalid replacement succeeded");
        };
        rejects(() => planLabels(docs, "", "X", "partial", locales));
        docs[1].graph.nodes[0].label = "編集中 / Changed";
        const stale = JSON.stringify(docs);
        rejects(() => applyLabels(docs, rows));
        if (JSON.stringify(docs) !== stale) throw Error("Stale preview applied partially");

        const item = docs[0].graph.nodes[0];
        item.label = "X\u3000$STEP1\t$STEP10 $STEP1. $STEP1\u00a0Y";
        const shared = new Set(["shared"]);
        const whole = planLabels([docs[0]], "$STEP1", "$&", "whole", shared);
        if (whole.length !== 1 || whole[0].after !== "X\u3000$&\t$STEP10 $STEP1. $&\u00a0Y")
            throw Error("Unicode spacing and literal symbols");
        const part = planLabels([docs[0]], "$STEP1", "Y", "partial", shared);
        if (part.length !== 1 || part[0].after !== "X\u3000Y\tY0 Y. Y\u00a0Y")
            throw Error("Partial matches");
        const ambiguous = planLabels([docs[0]], "$STEP1", "a / b / c", "whole", shared);
        rejects(() => applyLabels([docs[0]], ambiguous));
        item.label = "xa a a";
        if (planLabels([docs[0]], "a a", "b", "whole", shared)[0]?.after !== "xa b")
            throw Error("Overlapping boundary candidates");
        item.label = "a".repeat(160000);
        const start = performance.now();
        if (planLabels([docs[0]], "a".repeat(80000), "b", "whole", shared).length ||
            performance.now() - start > 1500) throw Error("Repeated prefix search");
        const sub = planLabels([doc], "単独", "更新", "whole", shared);
        if (sub.length !== 1 || sub[0].id !== "v" ||
            applyLabels([doc], sub)[0].subgraphs[0].graph.nodes[0].label !== "更新")
            throw Error("Shared label inside subgraph");
        const ja = planLabels([doc], "$STEP1", "XX", "whole", new Set(["ja"]));
        if (ja.length !== 2 || !ja.every(r => r.locale === "ja") || !ja.some(r => r.kind === "note"))
            throw Error("Japanese-only annotation filter");
    }""", fixture)

    opening = page.locator("#replaceLabels")
    dialog = page.locator("#replaceDialog")
    query = dialog.locator("#replaceQuery")
    replacement = dialog.locator("#replaceWith")
    preview = dialog.locator("#replacePreview")
    apply = dialog.locator("#replaceApply")
    checks = dialog.locator(".replaceCheck")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '編集 / Replace')", fixture)
        before = snapshot()
        opening.click()
        dialog.wait_for()
        labels.add(preview.inner_text())
        query.fill("$STEP1")
        replacement.fill("XX")
        page.select_option("#replaceMode", value="whole")
        query.dispatch_event("compositionstart")
        preview.evaluate("el => el.click()")
        assert checks.count() == 0 and snapshot() == before
        query.dispatch_event("compositionend")
        preview.click()
        assert checks.count() == 4 and not dialog.locator(".replaceCheck:checked").count()
        assert snapshot() == before
        dialog.locator('.replaceCheck[data-locale="ja"][data-node="$STEP1"]').check()
        dialog.locator('.replaceCheck[data-locale="en"][data-node="note"]').check()
        replacement.dispatch_event("compositionstart")
        apply.evaluate("el => el.click()")
        assert dialog.is_visible() and snapshot() == before
        replacement.dispatch_event("compositionend")
        apply.click()
        dialog.wait_for(state="hidden")
        expected = deepcopy(fixture)
        expected["graph"]["nodes"][0]["label"] = "XX AB CF $STEP10 / $STEP1 test"
        expected["layout"]["annotations"]["main"][0]["text"] = "$STEP1 記録 / XX note"
        assert page.evaluate("project") == expected
        assert page.evaluate("[undo.length, redo.length, dirty]") == [1, 0, True]
        page.click("#undo")
        assert page.evaluate("project") == fixture
        page.click("#redo")
        assert page.evaluate("project") == expected

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en multi-document label and note preview, literals, Unicode, stale rows, IME and undo")
