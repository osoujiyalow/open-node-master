"""Navigate a parent sequence preview without changing its saved graph or layout."""
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    parent = page.locator('#nodes [data-id="run"]')
    toggle = parent.locator("button.sequenceExpand")
    diagram = page.locator(".inlineSequence .inlineSequenceBody")
    cards = diagram.locator(".sequenceStep")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.reading_c") == expected, page.inner_text("#report")

    def show():
        if not diagram.is_visible():
            toggle.click()
        diagram.wait_for(state="visible")
        assert parent.evaluate("n => [n.offsetWidth, n.offsetHeight]") == [650, 270]

    def step(key):
        return diagram.locator(f'.sequenceStep[data-step="{key}"]')

    def check_row(keys):
        assert cards.evaluate_all("nodes => nodes.map(n => n.dataset.step)") == keys
        boxes = [step(key).bounding_box() for key in keys]
        for left, right in zip(boxes, boxes[1:]):
            assert left["x"] + left["width"] <= right["x"] + 1, boxes
            assert abs(left["y"] - right["y"]) < 2, boxes

    def enter(key, graph):
        show()
        step(key).click()
        page.wait_for_selector("#frameApply")
        assert page.evaluate("current().id") == graph
        assert page.locator("#frameBar [aria-current]").get_attribute("data-step") == key

    captions = set()
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="warmup")
        run([27.5, 0.5])
        original = page.evaluate("project")
        before = snapshot()
        saved = save()

        # Synthetic composition must block expansion, collapse and entry.
        page.dispatch_event("#search", "compositionstart")
        toggle.click()
        assert not diagram.is_visible()
        page.dispatch_event("#search", "compositionend")
        show()
        check_row(["0", "1", "cleanup"])
        captions.add((toggle.get_attribute("title"), step("cleanup").inner_text()))
        page.dispatch_event("#search", "compositionstart")
        step("1").click()
        toggle.click()
        assert diagram.is_visible()
        assert page.evaluate("scope === 0 && !frameTrail().length")
        page.dispatch_event("#search", "compositionend")
        assert snapshot() == before

        # Parent wiring remains usable while viewing the sequence.
        parent.locator('.pin[data-index="0"]').click()
        parent.locator(".pin.out").click()
        assert page.evaluate("wire") == "run"
        page.keyboard.press("Escape")
        assert page.evaluate("wire") is None
        run([27.5, 0.5])
        check_row(["0", "1", "cleanup"])
        assert save() == saved
        assert snapshot() == before
        toggle.click()
        assert not diagram.is_visible()

        for key, graph in [("0", "heat"), ("1", "readout"), ("cleanup", "reset")]:
            enter(key, graph)
            assert snapshot() == before
            run([27.5, 0.5])
            page.click("#frameBack")
            assert page.evaluate("scope === 0 && !frameTrail().length")
            assert snapshot() == before
        assert save() == saved

        # Prove the selected step is editable and undo targets that same step.
        enter("1", "readout")
        page.select_option("#frameOutput", value="remaining")
        page.click("#frameApply")
        run(0.5)
        page.click("#undo")
        assert page.evaluate("project") == original
        assert page.evaluate("current().id") == "readout"
        run([27.5, 0.5])
        page.click("#frameBack")

        # A sequence without a cleanup definition has just its ordinary steps.
        page.evaluate("""doc => {
            delete doc.graph.nodes.find(n => n.id === 'run').op.sequence.cleanup;
            load(doc, '後始末なし');
        }""", original)
        show()
        check_row(["0", "1"])
        run([27.5, 0.5])

        # Every occurrence refers to the same definition. The editor must
        # preserve the occurrence index across the page boundary.
        page.evaluate("""doc => {
            const seq = doc.graph.nodes.find(n => n.id === 'run').op.sequence;
            seq.steps = Array.from({length:101}, () => ({...seq.steps[0]}));
            delete seq.cleanup;
            load(doc, '101 steps');
        }""", original)
        before = snapshot()
        show()
        prev = parent.locator(".sequencePrev")
        next_page = parent.locator(".sequenceNext")
        assert prev.is_disabled() and next_page.is_enabled()
        assert cards.evaluate_all("xs => xs.map(x => x.dataset.step)") == [
            str(i) for i in range(100)
        ]
        next_page.click()
        check_row(["100"])
        assert prev.is_enabled() and next_page.is_disabled()
        for target in (step("100"), prev):
            assert target.evaluate("""el => {
                const dataTransfer = new DataTransfer();
                dataTransfer.setData('application/onm', 'add');
                const event = new DragEvent('drop', {
                    dataTransfer, bubbles:true, cancelable:true,
                });
                let reachedCanvas = false;
                const detect = () => { reachedCanvas = true; };
                const canvas = document.querySelector('#canvas');
                canvas.addEventListener('drop', detect);
                el.dispatchEvent(event);
                canvas.removeEventListener('drop', detect);
                return event.defaultPrevented && !reachedCanvas;
            }""")
            assert snapshot() == before
        prev.click()
        assert cards.count() == 100
        assert step("0").is_visible() and not step("100").count()
        next_page.click()
        enter("100", "heat")
        assert snapshot() == before
        page.click("#frameBack")
        assert snapshot() == before

    assert len(captions) == 2, captions
    assert not errors, errors
    browser.close()
    print("OK: ja/en sequence preview, steps and cleanup, synthetic IME, save stability and undo")
