"""IDE-004. Inspect cyclic and incomplete projects without modifying the open graph."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def ref(name, version=1):
    return {"id": name, "version": version}


def graph(*calls):
    return {"nodes": [{"id": f"call{i}", "op": {"call": target}} for i, target in enumerate(calls)]}


def definition(name, *calls, version=1):
    content = graph(*calls) if calls else {"nodes": [{"id": "call0", "op": {"constant": 1}}]}
    return {**ref(name, version), "output": "call0", "graph": content}


unsafe_label = '<img src=x onerror="window.injected=1">測定'
project = {
    "schema_version": 2,
    "graph": graph(ref("A"), ref("A"), ref("A", 2), ref("A", 3), ref(unsafe_label)),
    "subgraphs": [
        definition("A", ref("B")),
        definition("B", ref("C")),
        definition("C", ref("A")),
        definition("A", ref("C"), version=2),
        definition(unsafe_label),
        definition("unused"),
    ],
    "layout": {},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#dependencyDialog")
    rows = dialog.locator("#dependencyRows > li")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def show():
        page.click("#dependencies")
        dialog.wait_for(state="visible")
        assert snapshot() == before
        assert not dialog.locator("img").count()
        assert not page.evaluate("!!window.injected")
        return rows.evaluate_all("els => els.map(el => [+el.dataset.index, +el.dataset.depth])")

    def visit(index):
        dialog.locator(f'#dependencyRows > li[data-index="{index}"] button').click()
        dialog.wait_for(state="hidden")
        assert page.evaluate("scope") == index
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '依存関係')", project)
        before = snapshot()
        assert page.evaluate("[dirty, undo.length, redo.length]") == [False, 0, 0]
        # A@1 -> B -> C -> A@1. Ignore A@2, disconnected graphs and callers.
        page.select_option("#where", index=1)
        assert sorted(show()) == [[1, 0], [2, 1], [3, 2]]
        labels.add(page.inner_text("#dependencies"))
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert page.evaluate("scope") == 1 and snapshot() == before

        page.select_option("#where", index=0)
        # C has two paths. Its minimum depth is two through A@2.
        assert sorted(show()) == [[-1, 1], [0, 0], [1, 1], [2, 2], [3, 2], [4, 1], [5, 1]]
        assert unsafe_label in dialog.inner_text()
        missing = dialog.locator('#dependencyRows > li[data-index="-1"]')
        assert "A" in missing.inner_text() and "3" in missing.inner_text()
        assert not missing.locator("button:enabled:not(.repairOpen)").count()
        assert missing.locator(".repairOpen").is_enabled()
        visit(4)
        assert page.evaluate("[current().id, current().version]") == ["A", 2]
        assert sorted(show()) == [[1, 2], [2, 3], [3, 1], [4, 0]]
        visit(2)
        assert page.evaluate("current().id") == "B"
        assert sorted(show()) == [[1, 2], [2, 0], [3, 1]]
        visit(1)
        assert page.evaluate("[current().id, current().version]") == ["A", 1]

        # The two branch operations reference five distinct definitions in total.
        page.select_option("#example", label="conditional_regions")
        before = snapshot()
        assert sorted(show()) == [[0, 0], [1, 1], [2, 1], [3, 1], [4, 1], [5, 1]]
        visit(3)
        assert page.evaluate("current().id") == "unknown"
        assert show() == [[3, 0]]
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert snapshot() == before

    page.select_option("#example", label="warmup")
    before = snapshot()
    assert len(show()) == 6
    assert "reset @1" in dialog.inner_text() and "approach @1" in dialog.inner_text()
    assert "#2, #3" in dialog.inner_text()
    page.keyboard.press("Escape")
    dialog.wait_for(state="hidden")
    many = {
        "schema_version": 2,
        "graph": graph(*(ref(f"f{i}") for i in range(55))),
        "subgraphs": [definition(f"f{i}") for i in range(55)],
    }
    page.evaluate("doc => load(doc, 'many')", many)
    before = snapshot()
    assert len(show()) == 50
    dialog.get_by_role("button", name="Next", exact=True).press("Enter")
    assert rows.count() == 6 and "51–56 / 56" in dialog.inner_text()
    assert page.evaluate("document.activeElement.textContent") == "Previous"
    assert "#1" in rows.last.inner_text()
    page.keyboard.press("Enter")
    assert rows.count() == 50 and page.evaluate("document.activeElement.textContent") == "Next"
    page.keyboard.press("Enter")
    visit(55)

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en dependency scope, cycles, versions, missing references, literal text and navigation")
