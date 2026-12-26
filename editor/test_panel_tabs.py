"""UI-011. Switching front-panel pages preserves drafts and reveals invalid input."""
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
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    page.evaluate("""() => {
        const host = document.createElement("div");
        document.body.append(host);
        const tabs = document.createElement("div");
        host.append(tabs);
        const empty = panelTabs(tabs, [], null, () => {});
        if (empty.selected !== null || tabs.querySelector('[role=tab]'))
            throw Error("An empty tab list has no selection");
        empty.destroy();
        const pages = ["A","B"].map(id => {
            const element = document.createElement("section");
            host.append(element);
            return {id, label:"ページ " + id, element};
        });
        const input = document.createElement("input");
        pages[0].element.append(input);
        const changes = [];
        const controller = panelTabs(tabs, pages, "A", id => changes.push(id));
        input.value = "8";
        controller.select("B");
        if (controller.selected !== "B" || !pages[0].element.hidden || pages[1].element.hidden)
            throw Error("Only B should be visible");
        const previous = changes.length;
        let rejected = false;
        try { controller.select("missing"); } catch { rejected = true; }
        if (!rejected || controller.selected !== "B" || changes.length !== previous)
            throw Error("An unknown ID changed the active page");
        controller.select("A");
        if (controller.selected !== "A" || pages[0].element.hidden || !pages[1].element.hidden ||
            pages[0].element.querySelector("input")?.value !== "8")
            throw Error("A lost its state");
        controller.destroy();
        host.remove();
    }""")

    inputs = page.locator(".dash-inputs")
    outputs = page.locator(".dash-outputs")
    toggle = page.locator("#dashTabs")
    a = page.locator('[role="tab"][data-page="inputs"]')
    b = page.locator('[role="tab"][data-page="outputs"]')
    amplitude = inputs.locator('[data-input="amplitude"] input[type="number"]')
    pulses = inputs.locator('[data-input="pulses"] textarea')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def selected(tab, hidden):
        assert tab.get_attribute("aria-selected") == "true"
        assert hidden.get_attribute("aria-selected") == "false"
        assert inputs.is_visible() == (tab is a)
        assert outputs.is_visible() == (tab is b)
        assert amplitude.input_value() == "8"
        assert snapshot() == before

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="waveform")
        page.click("#front")
        before = snapshot()
        assert inputs.is_visible() and outputs.is_visible()
        toggle.click()
        amplitude.fill("8")
        selected(a, b)
        labels.add((a.inner_text(), b.inner_text()))
        amplitude.dispatch_event("compositionstart")
        b.evaluate("el => el.click()")
        selected(a, b)
        amplitude.dispatch_event("compositionend")
        b.click()
        selected(b, a)
        a.click()
        selected(a, b)
        for origin, key, target in [(a, "ArrowRight", b), (b, "ArrowLeft", a),
                                    (a, "End", b), (b, "Home", a)]:
            origin.press(key)
            selected(target, origin)
            assert target.evaluate("el => document.activeElement === el")

        original = pulses.input_value()
        pulses.fill('[1,"bad"]')
        b.click()
        selected(b, a)
        page.click("#dashRun")
        assert page.inner_text("#dashError").strip()
        selected(a, b)
        assert pulses.get_attribute("aria-invalid") == "true"
        assert pulses.evaluate("el => document.activeElement === el")
        assert page.evaluate("!job && node('amplitude').op.constant === 4")
        pulses.fill(original)
        b.click()
        selected(b, a)
        toggle.click()
        assert inputs.is_visible() and outputs.is_visible()
        assert amplitude.input_value() == "8" and snapshot() == before
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.waveform_v?.[0]") == 4
        assert page.evaluate("[node('amplitude').op.constant, undo.length]") == [8, 1]
        page.click("#diagram")
        page.click("#undo")
        assert page.evaluate("node('amplitude').op.constant") == 4

    assert len(labels) == 2, labels
    assert not errors, errors
    browser.close()
    print("OK: ja/en tabs, empty and unknown IDs, keyboard, draft retention, error focus, run and undo")
