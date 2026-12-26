"""UI-012. Validate the entire hierarchy and preserve nested expansion across searches."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def visible(pairs, expanded):
        return page.evaluate("""([pairs, expanded]) => {
            const items = pairs.map(([id,parent]) => Object.freeze({id,parent}));
            return visibleTreeRows(Object.freeze(items), new Set(expanded));
        }""", [pairs, expanded])

    chain = [["A", None], ["B", "A"], ["C", "B"]]
    assert visible([], []) == []
    assert visible(chain, ["A"]) == ["A", "B"]
    assert visible(chain[::-1], ["B"]) == ["A"]
    assert visible(chain[::-1], ["A", "B"]) == ["A", "B", "C"]
    forest = [["葉", "子"], ["子", "根"], ["根", None], ["兄弟", "根"], ["別", None]]
    assert visible(forest, ["根", "子"]) == ["根", "子", "葉", "兄弟", "別"]
    for invalid in [
        [["A", None], ["B", "A"], ["B", "A"]],
        [["A", None], ["B", "missing"]],
        [["A", None], ["B", "B"]],
        [["A", None], ["B", "C"], ["C", "D"], ["D", "B"]],
    ]:
        assert page.evaluate("""pairs => {
            const items = pairs.map(([id,parent]) => ({id,parent}));
            try { visibleTreeRows(items, new Set()); return false; }
            catch (error) { return !!error.message; }
        }""", invalid), invalid

    # Deterministic permutation of 50,000 items. No recursive stack is required.
    assert page.evaluate("""() => {
        const n = 50000;
        const items = Array.from({length:n}, (_, index) => {
            const i = (index * 7919 + 123) % n;
            return {id:String(i), parent:i === 0 ? null : String(i - 1)};
        });
        const expanded = new Set(items.map(row => row.id));
        const rows = visibleTreeRows(items, expanded);
        if (rows.length !== n || !rows.every((id,i) => id === String(i))) return false;
        expanded.delete('12');
        return visibleTreeRows(items, expanded).length === 13;
    }""")

    cdp = page.context.new_cdp_session(page)
    group = page.locator("#treeGroup")
    main = page.locator('[data-tree-scope="0"]')
    first = page.locator('[data-tree-scope="1"]')
    expand = first.locator(".tree-expand")
    child = first.locator('[data-tree-node="on"]')
    search = page.locator("#treeSearch")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="conditional_regions")
        before = snapshot()
        labels.add(group.inner_text())
        assert group.get_attribute("aria-expanded") == "true"
        assert first.is_visible() and main.is_visible() and not child.is_visible()
        expand.click()
        assert child.is_visible() and expand.get_attribute("aria-expanded") == "true"
        group.click()
        assert group.get_attribute("aria-expanded") == "false"
        assert not first.is_visible() and not child.is_visible() and main.is_visible()
        group.click()
        assert child.is_visible()
        group.click()

        # Search temporarily reveals collapsed ancestors without editing expansion state.
        search.fill("start")
        assert group.is_disabled() and expand.is_disabled()
        search.evaluate("input => { input.focus(); input.select(); }")
        cdp.send("Input.imeSetComposition", {"text":"てすと", "selectionStart":3, "selectionEnd":3})
        assert child.is_visible() and page.evaluate("treeQuery") == "start"
        cdp.send("Input.imeSetComposition", {"text":"", "selectionStart":0, "selectionEnd":0})
        assert search.input_value() == "start" and page.evaluate("treeQuery") == "start"
        assert group.get_attribute("aria-expanded") == "true" and child.is_visible()
        search.fill("")
        assert not group.is_disabled() and group.get_attribute("aria-expanded") == "false"
        assert not first.is_visible()
        group.click()
        assert child.is_visible()
        expand.click()
        assert not child.is_visible()
        search.fill("start")
        assert child.is_visible() and expand.is_disabled()
        search.fill("")
        assert not child.is_visible() and not expand.is_disabled()
        assert snapshot() == before
        expand.click()
        child.click()
        assert page.evaluate("[current().id, [...selected]]") == ["start", ["on"]]
        assert snapshot() == before

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en tree visibility, invalid hierarchies, 50k depth, search restoration and navigation")
