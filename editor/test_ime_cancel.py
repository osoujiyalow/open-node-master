"""Offline Chromium IME cancellation and overlapping fields, not a Windows IME."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


bundle = (Path(sys.argv[1]) if len(sys.argv) > 1 else
          DEFAULT_HTML)
examples = [
    ("bilingual", "sample", ".key", "測定開始", {"show_value": 42, "show_length": 4, "show_bytes": 12}),
    ("enumeration", "mode", '#enumItems [data-field="ja"]', "計測中",
     {"output": 42, "selected": {"type_id": "mode", "id": 2}}),
]


def compose(cdp, text):
    cdp.send("Input.imeSetComposition", {
        "text": text, "selectionStart": len(text), "selectionEnd": len(text),
    })


def select(field, start, end):
    field.evaluate("""(field, [start, end]) => {
        field.focus();
        field.setSelectionRange(start, end);
    }""", [start, end])


def state(page):
    return page.evaluate("[str(project), undo.length, dirty]")


def cancel_selection(page, cdp, fields, field, original):
    snapshot = fields.evaluate_all("fields => fields.map(f => f.value)")
    before = state(page)
    for start, end in [(0, len(original)), (1, 2)]:
        select(field, start, end)
        compose(cdp, "そくてい")
        assert page.evaluate("composing")
        assert field.input_value() == original[:start] + "そくてい" + original[end:]
        compose(cdp, "")
        page.wait_for_function("!composing")
        assert fields.evaluate_all("fields => fields.map(f => f.value)") == snapshot
        assert state(page) == before


def overlap(page, selector):
    # Chromium cannot start two native compositions concurrently. Simulate
    # delayed deliveries in both finish orders, including a stale duplicate.
    page.evaluate("""async selector => {
        const [a, b] = document.querySelectorAll(selector);
        const fire = (field, phase) => field.dispatchEvent(
            new CompositionEvent("composition" + phase, {bubbles:true}));
        function blocked() {
            if (!composing) throw Error("composition ended too early");
            $("run").click();
            if (job) throw Error("run started while composing");
        }
        for (const [first, last] of [[b, a], [a, b]]) {
            a.focus(); fire(a, "start");
            b.focus(); fire(b, "start");
            fire(first, "end");
            blocked();
            fire(first, "end");
            blocked();
            fire(last, "end");
            if (composing) throw Error("composition guard did not clear");
        }
        fire(a, "start"); fire(b, "start");
        b.remove();
        await new Promise(requestAnimationFrame);
        blocked();
        a.remove();
        await new Promise(requestAnimationFrame);
        if (composing) throw Error("detached fields still block execution");
    }""", selector)


def run(page, expected):
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")


def click_during_preedit(page, cdp, field, original):
    select(field, 0, len(original))
    compose(cdp, "そくてい")
    assert page.evaluate("composing")
    # A pointer press may end composition by moving focus before the click.
    # Observe both the active worker and its eventual result, even on fast runs.
    page.evaluate("""() => {
        window.inputTest = {previous:result, pressed:false};
        window.addEventListener('pointerdown', event => {
            inputTest.pressed = composing && event.target.closest('button') === $('run');
        }, {capture:true, once:true});
    }""")
    page.click("#run")
    assert page.evaluate("inputTest.pressed && !job && result === inputTest.previous")
    if page.evaluate("composing"):
        compose(cdp, "")
    page.wait_for_function("!composing")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1440, "height": 900}, offline=True)
    page.set_default_timeout(30000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_content(bundle.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="bilingual")
        page.click("#front")
        command = page.locator('[data-input="command"] textarea')
        select(command, 0, 4)
        compose(cdp, "そくてい")
        compose(cdp, "")
        page.wait_for_function("!composing")
        assert command.input_value() == "測定開始"
        assert not page.inner_text(".dash-toolbar small")
        page.evaluate("dashboard()")
        assert command.input_value() == "測定開始"
        page.click("#diagram")
        for example, node_id, selector, original, expected in examples:
            page.select_option("#example", label=example)
            card = '[data-id="' + node_id + '"]'
            page.click(card)
            fields = page.locator(selector)
            values = fields.evaluate_all("fields => fields.map(f => f.value)")
            field = fields.nth(values.index(original))
            cancel_selection(page, cdp, fields, field, original)
            before = state(page)
            overlap(page, selector)
            assert state(page) == before
            run(page, expected)
            # Reselect after intentionally removing both fields from the DOM.
            other = "command" if example == "bilingual" else "branch"
            page.click('[data-id="' + other + '"]')
            page.click(card)
            click_during_preedit(page, cdp, field, original)
            assert state(page) == before
            run(page, expected)
            assert page.evaluate("result !== inputTest.previous")
    for stop_button in ("run", "toolbarStop"):
        page.evaluate("""stopButton => {
          const field = $("search");
          field.dispatchEvent(new CompositionEvent('compositionstart', {bubbles:true}));
          let stopped = 0;
          const start = () => {
            job = {terminate: () => stopped++};
            syncExecutionTools();
          };
          const button = $(stopButton);
          const press = () => button.dispatchEvent(new PointerEvent('pointerdown',
              {bubbles:true, pointerId:42, button:0}));
          const click = () => button.dispatchEvent(new PointerEvent('click',
              {bubbles:true, pointerId:42, detail:1, cancelable:true}));
          start(); press(); click();
          if (job || stopped !== 1) throw Error('stop blocked');
          start(); press(); stop();
          field.dispatchEvent(new CompositionEvent('compositionend', {bubbles:true}));
          click();
          if (job || stopped !== 2) throw Error('stop restarted a finished worker');
        }""", stop_button)
    assert not errors, errors
    browser.close()
print("OK: selected IME cancellation, overlap, field removal and pointer guard in both languages")
