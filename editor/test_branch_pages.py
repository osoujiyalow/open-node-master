"""Page through a large branch without losing drafts or silently accepting duplicate keys."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
command = " 再測定😀か\u3099 "
start = {"id": "start", "version": 1}
stop = {"id": "stop", "version": 1}


def mapping(doc):
    return next(n["op"]["text_branch"] for n in doc["graph"]["nodes"] if n["id"] == "mode")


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
    mapping(example)["arms"] = {f"測定-{i:04d}": start for i in range(1020)}
    next(n for n in example["graph"]["nodes"] if n["id"] == "command")["op"]["constant"] = command
    editor = page.locator("#branchEditor")
    rows = editor.locator("#branchRows .branchRow")
    keys = rows.locator("textarea.branchKey")
    refs = rows.locator("select.branchRef")
    prev = editor.locator("#branchPrev")
    forward = editor.locator("#branchNext")
    indicator = editor.locator("#branchPage")

    def snapshot():
        return page.evaluate("str([project,undo,redo,dirty,scope])")

    def ref(name):
        idx = page.evaluate("id => defs().findIndex(d => d.id === id)", name)
        assert idx >= 0
        return str(idx)

    def run(status):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"status": status, "result": 12}, page.inner_text("#report")

    def check_page(size, default):
        assert keys.count() == size
        assert rows.count() == refs.count() == size + 1
        assert refs.last.input_value() == ref(default)
        assert indicator.is_visible() and indicator.inner_text().strip()
        return indicator.inner_text()

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '大量のキー')", example)
        original = page.evaluate("project")
        run("不明 / Unknown")
        page.locator('#nodes [data-id="mode"]').click()
        page.click("#editBranch")
        editor.wait_for(state="visible")
        before = snapshot()
        first_page = check_page(20, "unknown")
        assert prev.is_disabled() and forward.is_enabled()
        labels.add((prev.inner_text(), forward.inner_text()))
        old_key = keys.first.input_value()
        changed = "編集中\n1ページ"
        keys.first.fill(changed)
        refs.first.select_option(value=ref("stop"))
        refs.last.select_option(value=ref("start"))

        keys.first.dispatch_event("compositionstart")
        forward.dispatch_event("click")
        assert check_page(20, "start") == first_page and keys.first.input_value() == changed
        keys.first.dispatch_event("compositionend")
        forward.click()
        second_page = check_page(20, "start")
        assert first_page != second_page
        second_key = keys.last.input_value()
        keys.last.fill("2ページ目の編集")
        prev.click()
        assert check_page(20, "start") == first_page
        assert keys.first.input_value() == changed and refs.first.input_value() == ref("stop")
        forward.click()
        assert keys.last.input_value() == "2ページ目の編集"

        # Exactly 51 full pages. A new row creates page 52, deleting it returns to 51.
        page.click("#branchAdd")
        last_page = check_page(1, "start")
        assert forward.is_disabled() and prev.is_enabled()
        rows.first.locator(".branchDelete").click()
        assert check_page(20, "start") != last_page and forward.is_disabled()
        page.click("#branchAdd")
        assert check_page(1, "start") == last_page
        keys.first.fill(changed)
        refs.first.select_option(value=ref("stop"))
        prev.click()
        check_page(20, "start")
        assert snapshot() == before
        page.click("#branchApply")
        page.wait_for_function("document.querySelector('#branchError')?.textContent.trim().length > 0")
        assert check_page(1, "start") == last_page
        assert keys.first.input_value() == changed and refs.first.input_value() == ref("stop")
        assert keys.first.evaluate("el => el === document.activeElement")
        assert snapshot() == before
        keys.first.fill(command)
        prev.click()
        page.click("#branchApply")
        editor.wait_for(state="hidden")
        expected = deepcopy(mapping(original))
        del expected["arms"][old_key], expected["arms"][second_key]
        expected["arms"].update({changed: stop, "2ページ目の編集": start, command: stop})
        expected["default"] = start
        assert mapping(page.evaluate("project")) == expected
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        run("停止 / Stopped")
        page.click("#undo")
        assert page.evaluate("project") == original
        run("不明 / Unknown")
        page.click("#redo")
        run("停止 / Stopped")

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert mapping(json.loads(data)) == expected
        name = "大量分岐-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)
        assert mapping(page.evaluate("project")) == expected
        run("停止 / Stopped")

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en 1021 branch keys, IME, page drafts, duplicate focus, undo and reload")
