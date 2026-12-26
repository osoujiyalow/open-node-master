"""Preview one conditional subgraph on the main diagram without choosing its runtime path."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def node(doc, name):
    return next(n for n in doc["graph"]["nodes"] if n["id"] == name)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="conditional_regions")
    example = page.evaluate("project")
    body = page.locator("#nodes .inlineBranchBody")
    choice = body.locator("select.branchChoice")
    options = choice.locator("option")
    children = body.locator(".branchStage .branchBodyNode[data-body-id]")
    open_target = body.locator(".branchOpen")

    def toggle(name):
        page.locator(f'#nodes [data-id="{name}"] .branchExpand').click()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def check(*expected):
        assert body.is_visible() and choice.is_visible()
        ids = children.evaluate_all("els => els.map(el => el.dataset.bodyId)")
        assert sorted(ids) == sorted(expected), ids
        assert snapshot() == before

    def select_key(key):
        index, = [i for i, label in enumerate(options.all_text_contents()) if key in label]
        choice.select_option(index=index)

    def run(status):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"status": status, "result": 12}, page.inner_text("#report")

    def save():
        with page.expect_download() as saved:
            page.click("#save")
        return json.loads(saved.value.path().read_bytes())

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '条件分岐')", example)
        baseline = save()
        before = snapshot()
        toggle("mode")
        check("on")
        assert options.count() == 5
        assert "測定開始" in choice.locator("option:checked").text_content()
        assert ("既定" if lang == "ja" else "Default") in options.last.text_content()
        labels.add((options.last.text_content(), open_target.inner_text()))
        select_key("停止")
        check("off")
        run("測定中 / Running")
        assert save() == baseline
        check("off")
        choice.select_option(index=4)
        check("other")
        page.dispatch_event("#search", "compositionstart")
        open_target.click()
        children.first.click()
        toggle("mode")
        check("other")
        page.dispatch_event("#search", "compositionend")
        toggle("mode")
        assert not body.is_visible() and snapshot() == before
        toggle("mode")
        select_key("Stop")
        check("off")
        children.first.click()
        assert page.evaluate("current().id") == "stop"
        assert page.evaluate("[...selected]") == ["off"]

        page.evaluate("doc => load(doc, '真偽分岐')", example)
        before = snapshot()
        toggle("guard")
        assert options.count() == 2
        # The selector is a comparison. Preview the first body even though zero selects false.
        check("x", "y", "quotient")
        run("測定中 / Running")
        choice.select_option(index=1)
        check("raw", "unused")
        open_target.click()
        assert page.evaluate("current().id") == "fallback"

        doc = deepcopy(example)
        node(doc, "command")["op"]["constant"] = "未登録"
        node(doc, "positive").update(op={"constant": False}, inputs=[])
        page.evaluate("doc => load(doc, '既定')", doc)
        before = snapshot()
        toggle("mode")
        check("other")
        run("不明 / Unknown")
        toggle("mode")
        toggle("guard")
        check("raw", "unused")
        choice.select_option(index=0)
        check("x", "y", "quotient")
        run("不明 / Unknown")
        assert snapshot() == before

        doc = deepcopy(example)
        node(doc, "command")["op"]["constant"] = "測定-042"
        node(doc, "mode")["op"]["text_branch"]["arms"] = {
            f"測定-{i:03d}": {"id": "stop" if i == 42 else "start", "version": 1}
            for i in range(43)
        }
        page.evaluate("doc => load(doc, 'ページ')", doc)
        before = snapshot()
        toggle("mode")
        check("off")
        assert "測定-042" in choice.locator("option:checked").text_content()
        assert options.count() == 4
        prev = body.locator(".branchPrev")
        forward = body.locator(".branchNext")
        page.dispatch_event("#search", "compositionstart")
        prev.click()
        check("off")
        assert options.count() == 4
        page.dispatch_event("#search", "compositionend")
        prev.click()
        assert options.count() == 20
        select_key("測定-020")
        check("on")
        run("停止 / Stopped")
        forward.click()
        assert options.count() == 4
        choice.select_option(index=3)
        check("other")
        open_target.click()
        assert page.evaluate("current().id") == "unknown"

        page.evaluate("doc => load(doc, 'header')", example)
        toggle("mode")
        select_key("停止")
        page.locator('#nodes [data-id="mode"] .nodeTitle').dblclick()
        assert page.evaluate("current().id") == "stop"

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en conditional previews, constant and dynamic selection, IME, pages and navigation")
