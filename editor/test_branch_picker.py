"""Bound the branch inspector to one page and resolve the actual filtered destination."""
from copy import deepcopy
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def arms(doc):
    return next(n["op"]["text_branch"]["arms"] for n in doc["graph"]["nodes"] if n["id"] == "mode")


def ref(name):
    return {"id": name, "version": 1}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="conditional_regions")
    example = page.evaluate("project")
    large = deepcopy(example)
    entries = arms(large)
    entries.clear()
    entries.update({f"測定-{i:04d}": ref("start") for i in range(992)})
    entries.update({f"校正-{i:02d}": ref("stop" if i == 24 else "start") for i in range(25)})
    entries.update({" 再測定か\u3099 ": ref("stop"), "再測定か\u3099": ref("start"), " 再測定が ": ref("start")})
    assert len(entries) == 1020
    pick = page.locator("#branchTarget")
    options = pick.locator("option")
    search = page.locator("#branchSearch")
    prev = page.locator("#branchPickPrev")
    forward = page.locator("#branchPickNext")
    indicator = page.locator("#branchPickPage")

    def inspect(doc, name="mode"):
        page.evaluate("doc => load(doc, '検索 / Search')", doc)
        page.locator(f'#nodes [data-id="{name}"]').click()
        pick.wait_for(state="visible")

    def snapshot():
        return page.evaluate("str([project,undo,redo,dirty,scope])")

    def check(size):
        page.wait_for_function("n => document.querySelector('#branchTarget').options.length === n", arg=size + 1)
        texts = options.all_text_contents()
        assert len(texts) == size + 1 <= 21
        assert "unknown" in texts[-1]
        assert ("既定" if lang == "ja" else "Default") in texts[-1]
        assert snapshot() == before
        return texts[:-1]

    def open_target(index, expected):
        pick.select_option(index=index)
        page.click("#openBranchTarget")
        assert page.evaluate("current().id") == expected
        assert page.evaluate("[undo.length, redo.length]") == [0, 0]

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        for kind, count, target in [("mode", 5, "unknown"), ("guard", 2, "fallback")]:
            inspect(example, kind)
            assert not search.is_visible() and not indicator.is_visible()
            assert options.count() == count
            open_target(count - 1, target)

        boundary = deepcopy(large)
        small = arms(boundary)
        for key in list(small)[20:]:
            del small[key]
        inspect(boundary)
        assert not search.is_visible() and options.count() == 21
        small["追加"] = ref("stop")
        inspect(boundary)
        before = snapshot()
        assert search.is_visible()
        check(20)
        forward.click()
        assert "追加" in check(1)[0]
        open_target(0, "stop")

        inspect(large)
        before = snapshot()
        first = check(20)
        assert prev.is_disabled() and forward.is_enabled()
        marker = indicator.inner_text()
        forward.click()
        assert set(first).isdisjoint(check(20))
        assert marker and marker != indicator.inner_text()
        prev.click()
        assert check(20) == first

        # Avoid synthetic replacement of the active composition by Playwright fill.
        search.focus()
        search.dispatch_event("compositionstart")
        search.evaluate("""el => {
            el.value = "校正";
            el.dispatchEvent(new InputEvent("input", {bubbles:true, isComposing:true}));
        }""")
        assert check(20) == first
        search.dispatch_event("compositionend")
        page.wait_for_function("document.querySelector('#branchTarget option').textContent.includes('校正')")
        assert all("校正" in item for item in check(20))
        forward.click()
        second = check(5)
        assert forward.is_disabled() and prev.is_enabled()
        assert all("校正" in item for item in second)
        open_target(next(i for i, text in enumerate(second) if "校正-24" in text), "stop")

        inspect(large)
        before = snapshot()
        search.fill("top")
        assert all("stop" in item for item in check(2))
        search.fill("か\u3099")
        assert all("か\u3099" in item for item in check(2))
        search.fill("  再測定")
        check(0)
        search.fill(" 再測定か\u3099 ")
        assert "stop" in check(1)[0]
        open_target(0, "stop")

        inspect(large)
        before = snapshot()
        search.fill("該当なし")
        check(0)
        search.fill("")
        assert check(20) == first
        search.fill("該当なし")
        check(0)
        open_target(0, "unknown")

        versioned = deepcopy(large)
        first = next(d for d in versioned["subgraphs"] if d["id"] == "start")
        versioned["subgraphs"].append({**first, "version": 2})
        arms(versioned)["新版"] = {"id":"start","version":2}
        arms(versioned)["未解決"] = {"id":"start","version":99}
        inspect(versioned)
        before = snapshot()
        search.fill("未解決")
        check(1)
        assert page.locator("#openBranchTarget").is_disabled()
        search.fill("新版")
        check(1)
        open_target(0, "start")
        assert page.evaluate("current().version") == 2
        inspect(versioned)
        search.fill("新版")
        page.evaluate("defs().push(clone(lookup({id:'start',version:2})))")
        pick.dispatch_event("change")
        assert page.locator("#openBranchTarget").is_disabled()
        page.evaluate("defs().pop()")
    assert not errors, errors
    browser.close()
    print("OK: ja/en branch inspector, bounded pages, reference search, IME and exact Unicode")
