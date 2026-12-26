"""Edit conditional calls in the bilingual offline editor and execute the saved graph."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
command = " 再開😀か\u3099 "
running = "測定中 / Running"
unknown = "不明 / Unknown"


def branch(project, name):
    return next(n["op"] for n in project["graph"]["nodes"] if n["id"] == name)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="conditional_regions")
    example = page.evaluate("project")
    branch(example, "command")["constant"] = command
    branch(example, "scale")["constant"] = 3
    editor = page.locator("#branchEditor")
    rows = editor.locator("#branchRows .branchRow")
    keys = rows.locator("textarea.branchKey")
    refs = rows.locator("select.branchRef")
    apply = editor.locator("#branchApply")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def ref(name):
        index = page.evaluate("id => defs().findIndex(d => d.id === id)", name)
        assert index >= 0
        return str(index)

    def edit(name):
        page.locator(f'#nodes [data-id="{name}"]').click()
        page.click("#editBranch")
        editor.wait_for(state="visible")

    def run(status, result):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"status": status, "result": result}, page.inner_text("#report")

    def reject(before):
        apply.click()
        assert editor.is_visible()
        page.wait_for_function("document.querySelector('#branchError')?.textContent.trim().length > 0")
        assert page.inner_text("#branchError").strip()
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '条件分岐')", example)
        original = page.evaluate("project")
        run(unknown, 4)
        edit("mode")
        before = snapshot()
        labels.add(apply.inner_text())
        assert rows.count() == refs.count() == 5 and keys.count() == 4
        assert refs.last.input_value() == ref("unknown")
        assert {k.input_value() for k in keys.all()} == {"測定開始", "停止", "Start", "Stop"}
        page.click("#branchAdd")
        assert rows.count() == 6
        rows.nth(4).locator(".branchDelete").click()
        assert rows.count() == 5
        keys.first.fill("破棄する編集")
        page.click("#branchCancel")
        editor.wait_for(state="hidden")
        assert snapshot() == before

        edit("mode")
        page.click("#branchAdd")
        assert keys.count() == 5 and refs.last.input_value() == ref("unknown")
        keys.last.fill("測定開始")
        refs.nth(4).select_option(value=ref("start"))
        reject(before)
        keys.last.fill(command)
        refs.nth(4).select_option(value=ref("ratio"))
        reject(before)
        refs.nth(4).select_option(value=ref("start"))
        keys.last.dispatch_event("compositionstart")
        apply.click()
        assert editor.is_visible() and snapshot() == before
        keys.last.dispatch_event("compositionend")
        assert keys.last.input_value() == command
        apply.click()
        editor.wait_for(state="hidden")
        edited = deepcopy(original)
        branch(edited, "mode")["text_branch"]["arms"][command] = {"id": "start", "version": 1}
        assert page.evaluate("project") == edited
        assert page.evaluate("[undo.length, redo.length]") == [1, 0]
        run(running, 4)
        page.click("#undo")
        assert page.evaluate("project") == original
        run(unknown, 4)
        page.click("#redo")
        assert page.evaluate("project") == edited

        edit("guard")
        assert keys.count() == 0 and refs.count() == rows.count() == 2
        assert [s.input_value() for s in refs.all()] == [ref("ratio"), ref("fallback")]
        refs.first.select_option(value=ref("fallback"))
        refs.last.select_option(value=ref("ratio"))
        apply.click()
        editor.wait_for(state="hidden")
        swapped = deepcopy(edited)
        guard = branch(swapped, "guard")["branch"]
        guard["when_true"], guard["when_false"] = guard["when_false"], guard["when_true"]
        assert page.evaluate("project") == swapped
        assert page.evaluate("undo.length") == 2
        run(running, 12)
        page.click("#undo")
        assert page.evaluate("project") == edited
        run(running, 4)
        page.click("#redo")
        run(running, 12)

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        serialized = json.loads(data.decode("utf-8"))
        for name in ("mode", "guard"):
            assert branch(serialized, name) == branch(swapped, name)
        filename = "条件分岐-" + lang
        page.set_input_files("#file", {"name": filename + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=filename)
        run(running, 12)
        edit("mode")
        saved_keys = [k.input_value() for k in keys.all()]
        assert saved_keys.count(command) == 1
        index = saved_keys.index(command)
        assert refs.nth(index).input_value() == ref("start")
        rows.nth(index).locator(".branchDelete").click()
        apply.click()
        editor.wait_for(state="hidden")
        run(unknown, 12)
        page.click("#undo")
        run(running, 12)

    # All targets agree on a new type, but a consumer requires the original text.
    downstream = deepcopy(example)
    downstream["subgraphs"].append({"id":"numeric", "version":1, "output":"x",
                                    "graph":{"nodes":[{"id":"x","op":{"constant":1}}]}})
    downstream["graph"]["nodes"].append({"id":"len","op":"length","inputs":["mode"]})
    page.evaluate("doc => load(doc, 'downstream')", downstream)
    edit("mode")
    before = snapshot()
    for select in refs.all():
        select.select_option(value=ref("numeric"))
    reject(before)
    page.click("#branchCancel")
    editor.wait_for(state="hidden")

    # An incomplete, disconnected node must not prevent editing these keys.
    draft = deepcopy(example)
    draft["graph"]["nodes"].append({"id":"unfinished","op":"add","inputs":[]})
    page.evaluate("doc => load(doc, 'draft')", draft)
    edit("mode")
    for key in ["", "__proto__", "が", "か\u3099"]:
        page.click("#branchAdd")
        keys.last.fill(key)
    apply.click()
    editor.wait_for(state="hidden")
    arms = branch(json.loads(page.evaluate("str(project)")), "mode")["text_branch"]["arms"]
    assert len(arms) == 8 and "__proto__" in arms and "" in arms, arms
    # An unrelated error must not hide a broken caller of a nested branch.
    nested = deepcopy(downstream)
    nested["subgraphs"].append({"id":"nested", "version":1, "output":"mode",
                                 "graph":{"nodes":nested["graph"]["nodes"][:2]}})
    nested["graph"]["nodes"] = [
        {"id":"a_error","op":"add","inputs":[]},
        {"id":"child","op":{"call":{"id":"nested","version":1}}},
        {"id":"len","op":"length","inputs":["child"]},
        {"id":"out","op":"display","inputs":["len"]},
    ]
    page.evaluate("doc => {load(doc, 'nested'); go(defs().length)}", nested)
    edit("mode")
    before = snapshot()
    for select in refs.all():
        select.select_option(value=ref("numeric"))
    reject(before)
    page.click("#branchCancel")
    editor.wait_for(state="hidden")
    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en branch editor, UTF-8, IME, duplicate and type errors, Boolean swap, reload and undo")
