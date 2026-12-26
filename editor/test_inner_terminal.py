"""Choose the next state and stop signal in an expanded For or While."""
from copy import deepcopy
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def owner(doc):
    return next(n for n in doc["graph"]["nodes"] if n["id"] == "loop")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    example = page.evaluate("project")
    example["subgraphs"][0]["graph"]["nodes"].append({"id": "finish", "op": {"constant": True}})
    loop = page.locator('#nodes [data-id="loop"]')
    output = loop.locator('.innerTerminal[data-role="output"]')
    stop = loop.locator('.innerTerminal[data-role="stop"]')

    def source(identifier):
        return loop.locator(f'.innerOutput[data-body-id="{identifier}"]')

    def expand():
        if not loop.locator(".loopDiagram").is_visible():
            loop.locator(".loopExpand").click()

    def load(doc):
        page.evaluate("doc => load(doc, '枠内の端子 / Loop terminals')", doc)
        expand()
        assert not output.is_visible() and not stop.is_visible()

    def snapshot():
        return page.evaluate("str([project,undo,redo,dirty,scope,frameTrail()])")

    def run(final, history):
        page.click("#run")
        page.wait_for_function("!job")
        expected = {"final": final}
        if lang == "ja":
            expected.update(history=history, completed=len(history))
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def unchanged(identifier, control):
        before = snapshot()
        source(identifier).click()
        if control.is_visible() and control.is_enabled():
            control.click()
        assert snapshot() == before, identifier
        if source(identifier).get_attribute("aria-pressed") == "true":
            source(identifier).click()
        assert not output.is_visible() and not stop.is_visible()

    labels = set()
    for lang in ("ja", "en"):
        doc = deepcopy(example)
        if lang == "en":
            page.click("#lang")
            n = owner(doc)
            n["op"] = {"while_loop": {"body": n["op"]["for_loop"]["body"], "max_iterations": 5}}
            n["inputs"] = ["seed"]
            doc["graph"]["nodes"] = [n for n in doc["graph"]["nodes"]
                                      if n["id"] in ("seed", "loop", "final")]
        assert page.locator("html").get_attribute("lang") == lang
        load(doc)
        original = page.evaluate("project")
        run(5, [3, 4, 5])
        before = snapshot()
        source("limit").click()
        assert output.is_visible() and stop.is_visible()
        labels.add((output.inner_text(), stop.inner_text(), output.get_attribute("aria-label"),
                    stop.get_attribute("aria-label"), output.get_attribute("title"), stop.get_attribute("title")))
        page.keyboard.press("Escape")
        assert not output.is_visible() and not stop.is_visible()
        assert snapshot() == before
        # Neither reassigning the same ID nor supplying the wrong type creates history.
        unchanged("next", output)
        unchanged("done", stop)
        unchanged("limit", stop)
        unchanged("finish", output)
        assert snapshot() == before

        source("finish").click()
        page.dispatch_event("#search", "compositionstart")
        stop.click()
        assert snapshot() == before
        page.dispatch_event("#search", "compositionend")
        if not stop.is_visible():
            source("finish").click()
        stop.click()
        stopped = deepcopy(original)
        stopped["subgraphs"][0]["stop"] = "finish"
        assert page.evaluate("project") == stopped
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 1, 0]
        assert loop.locator('.loopStop[data-body-id="finish"]').is_visible()
        run(3, [3])
        source("limit").click()
        output.click()
        changed = deepcopy(stopped)
        changed["subgraphs"][0]["output"] = "limit"
        assert page.evaluate("project") == changed
        assert page.evaluate("[scope, undo.length, redo.length]") == [0, 2, 0]
        assert loop.locator('.loopNext[data-body-id="limit"]').is_visible()
        run(4, [4])
        page.click("#undo")
        assert page.evaluate("project") == stopped
        run(3, [3])
        page.click("#undo")
        assert page.evaluate("project") == original
        run(5, [3, 4, 5])
        page.click("#redo")
        page.click("#redo")
        assert page.evaluate("project") == changed
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        body, = json.loads(data)["subgraphs"]
        assert body["output"] == "limit" and body["stop"] == "finish"
        name = "設定-" + lang
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("n => !job && name === n", arg=name)
        run(4, [4])

        # Inferring the output type of a comparison is insufficient when an operand is missing.
        doc["subgraphs"][0]["graph"]["nodes"].append(
            {"id": "incomplete", "op": "greater", "inputs": ["state"]})
        load(doc)
        before = snapshot()
        if source("incomplete").is_visible() and source("incomplete").is_enabled():
            unchanged("incomplete", stop)
        assert snapshot() == before

    assert len(labels) == 2, labels
    # A value already exported by name cannot also become the main output.
    published = deepcopy(example)
    published["subgraphs"][0]["exports"] = ["limit", "finish"]
    published["graph"]["nodes"].append({
        "id": "collector", "op": {"collect": {"value": "limit", "accept": "finish"}},
        "inputs": ["loop"],
    })
    load(published)
    unchanged("limit", output)

    load(page.evaluate("examples.collect"))
    unchanged("i", output)
    source("limit").click()
    output.click()
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result?.outputs") == {"accepted":[4], "positions":[1], "history":[4,4]}

    load(example)
    source("i").click()
    output.click()
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result?.outputs") == {"final":4, "completed":5, "history":[0,1,2,3,4]}

    # A dormant stop ID must not enable an early exit in a fixed-count For.
    fixed = deepcopy(example)
    del owner(fixed)["op"]["for_loop"]["early_exit"]
    load(fixed)
    before = snapshot()
    source("limit").click()
    assert output.is_visible() and not stop.is_visible()
    page.keyboard.press("Escape")
    assert snapshot() == before
    shared = deepcopy(example)
    shared["graph"]["nodes"].append({**deepcopy(owner(shared)), "id": "other"})
    load(shared)
    before = snapshot()
    if source("limit").is_visible() and source("limit").is_enabled():
        source("limit").click()
    assert not output.is_visible() and not stop.is_visible()
    assert snapshot() == before
    assert not errors, errors
    browser.close()
    print("OK: inner For/While terminals, IME, types, no-op, undo, reload and stop availability")
