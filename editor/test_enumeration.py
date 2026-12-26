"""Verify TYP-012, CTL-004 and UI-006 on offline Chromium with a real WASI run.

Chromium generates composition updates. Late composition ends are synthetic.
This does not exercise a native Windows IME.
"""
import json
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
mode = '[data-id="mode"]'
branch = '[data-id="branch"]'
row = '#enumItems [data-item-id="2"]'
label = row + ' [data-field="ja"]'
apply = "#panel .primary"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1440, "height": 900}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept("EnumPart") if dialog.type == "prompt" else dialog.accept())
    page.set_content(bundle.read_text(encoding="utf-8"), timeout=60000)
    cdp = page.context.new_cdp_session(page)

    def run(item_id, value):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {
            "output": value, "selected": {"type_id": "mode", "id": item_id}
        }, page.inner_text("#report")

    def inspect_selection(language, text):
        before = page.evaluate("[str(project), undo.length, dirty]")
        page.click(mode)
        assert page.input_value("#enumSelected") == "2"
        assert text in page.inner_text("#enumSelected option:checked")
        assert page.locator("html").get_attribute("lang") == language
        # Clicking a label and visiting another row must not commit edits.
        page.click(label)
        assert page.evaluate("""async () => {
            const field = id => document.querySelector(
                '#enumItems [data-item-id="' + id + '"] [data-field="ja"]');
            const a = field(2), b = field(0);
            const startValue = a.value;
            const fire = (input, phase) => input.dispatchEvent(
                new CompositionEvent('composition' + phase, {bubbles:true}));
            for (let i=0; i<100; i++) {
                const start = performance.now();
                a.focus(); fire(a,'start');
                b.focus(); fire(b,'start');
                fire(a,'end');
                if (!composing) return false;
                $('run').click();
                fire(b,'end');
                await new Promise(requestAnimationFrame);
                if (job || composing || a.value !== startValue || b.value !== '停止' ||
                    performance.now() - start > 2000) return false;
            }
            return true;
        }""")
        assert page.evaluate("[str(project), undo.length, dirty]") == before

    page.select_option("#example", label="enumeration")
    run(2, 42)
    inspect_selection("ja", "計測中")
    page.fill(label, "")
    cdp.send("Input.imeSetComposition", {"text": "しゅうろくちゅう",
                                         "selectionStart": 8, "selectionEnd": 8})
    assert page.evaluate("composing")
    cdp.send("Input.insertText", {"text": "収録中"})
    assert page.input_value(label) == "収録中" and not page.evaluate("composing")
    assert "収録中" in page.inner_text("#enumSelected option:checked")
    page.click(row + ' [data-action="up"]')
    page.click(apply)
    page.click("#undo")
    assert page.evaluate("node('mode').op.enum_select.definition.items[1].ja") == "計測中"
    page.click("#redo")
    run(2, 42)
    with page.expect_download() as saved:
        page.click("#save")
    data = saved.value.path().read_bytes()
    nodes = {n["id"]: n for n in json.loads(data.decode("utf-8"))["graph"]["nodes"]}
    selection = nodes["mode"]["op"]["enum_select"]
    assert selection["selected"] == 2
    items = selection["definition"]["items"]
    assert [item["id"] for item in items] == [2, 0]
    assert items[0]["ja"] == "収録中" and items[0]["en"] == "Measuring"
    assert nodes["branch"]["inputs"] == ["mode"]
    assert nodes["branch"]["op"]["enum_case"]["arms"] == {"0": 0, "2": 42}
    assert nodes["output"]["inputs"] == ["branch"] and nodes["selected"]["inputs"] == ["mode"]

    page.click("#lang")
    page.set_input_files("#file", {"name": "列挙.onm", "mimeType": "application/json", "buffer": data})
    page.wait_for_function("!job && name === '列挙'")
    inspect_selection("en", "Measuring")
    assert page.input_value(label) == "収録中"
    run(2, 42)
    page.click(branch)
    arm = '#enumArms [data-arm-id="2"] input'
    assert page.input_value(arm) == "42"
    for invalid in ("null", "{}", "[true]", '{"dtype":"i8","value":"256"}'):
        page.fill(arm, invalid)
        page.click(apply)
        assert page.locator("#report.error").count()
        assert page.evaluate("node('branch').op.enum_case.arms[2]") == 42
    page.fill(arm, "73")
    page.click(apply)
    run(2, 73)
    page.click("#undo")
    run(2, 42)
    page.click("#front")
    assert page.locator('.dash-field[data-input="mode"] .sliderOpen').count() == 0
    page.select_option('#dashboard select[data-enum-id="mode"]', value="0")
    page.click("#dashRun")
    page.wait_for_function("!job")
    assert page.evaluate("result.outputs.selected.id === 0 && result.outputs.output === 0")
    page.click("#diagram")
    page.click(mode)
    page.select_option("#enumSelected", value="2")
    page.click(apply)
    run(2, 42)

    # A removed selection is unresolved, never replaced by the first item.
    page.click(mode)
    page.click(row + ' [data-action="delete"]')
    assert "Unresolved" in page.inner_text("#enumSelected option:checked")
    page.click(apply)
    assert page.evaluate("node('mode').op.enum_select.selected") == 2
    page.click("#run")
    page.wait_for_function("!job")
    assert "ENUM_UNKNOWN" in page.inner_text("#report"), page.inner_text("#report")
    page.click("#undo")
    run(2, 42)
    # Extract the selector and all its cases, keeping both external displays.
    page.click(mode)
    page.click(branch, modifiers=["Shift"])
    page.click(branch, button="right")
    page.click('#menu [data-action="extract"]')
    assert page.evaluate("defs().some(d => d.id === 'EnumPart')")
    run(2, 42)

    # Scenario 11. Both items start with different names so a missed commit
    # cannot pass by retaining the original caption. Keep English labels.
    def compose(text):
        cdp.send("Input.imeSetComposition", {
            "text": text, "selectionStart": len(text), "selectionEnd": len(text),
        })

    def signature(graph):
        nodes = {n["id"]: n for n in graph["nodes"]}
        assert len(nodes) == len(graph["nodes"]) == 4
        return (nodes["mode"]["op"]["enum_select"], nodes["branch"]["op"]["enum_case"],
                {key: node.get("inputs", []) for key, node in nodes.items()})

    for language, other in (("ja", "en"), ("en", "ja")):
        if page.locator("html").get_attribute("lang") != language:
            page.click("#lang")
        original = page.evaluate("examples.enumeration")
        selection, cases, wiring = signature(original["graph"])
        items = selection["definition"]["items"]
        assert [item["id"] for item in items] == [0, 2]
        items[0].update(name="休止", ja="休止")
        page.evaluate("doc => load(doc, '列挙の編集')", original)
        page.click(mode)
        before = page.evaluate("str([project, undo, redo, dirty])")
        for item, reading, text in ((items[1], "そくていかいし", "測定開始"), (items[0], "ていし", "停止")):
            for key in ("name", "ja"):
                field = page.locator(f'#enumItems [data-item-id="{item["id"]}"] [data-field="{key}"]')
                field.select_text()
                compose(reading)
                assert page.evaluate("composing")
                compose("")
                page.wait_for_function("!composing")
                assert field.input_value() == item[key]
                field.select_text()
                compose(reading)
                cdp.send("Input.insertText", {"text": text})
                assert field.input_value() == text and page.evaluate("!composing && !job")
                item[key] = text
        assert page.evaluate("str([project, undo, redo, dirty])") == before
        page.click(apply)
        page.click("#undo")
        assert page.evaluate("node('mode').op.enum_select.definition.items.map(i => i.ja)") == ["休止", "計測中"]
        page.click("#redo")
        expected = (selection, cases, wiring)
        assert signature(page.evaluate("project.graph")) == expected
        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        assert signature(json.loads(data.decode("utf-8"))["graph"]) == expected

        page.click("#lang")
        assert page.locator("html").get_attribute("lang") == other
        page.evaluate("load(examples.bilingual, '別の文書')")
        filename = "列挙-" + language
        page.set_input_files("#file", {"name": filename + ".onm", "mimeType": "application/json", "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=filename)
        assert signature(page.evaluate("project.graph")) == expected
        run(2, 42)
        page.click(mode)
        assert items[1][other] in page.inner_text("#enumSelected option:checked")
        page.select_option("#enumSelected", value="0")
        assert items[0][other] in page.inner_text("#enumSelected option:checked")
        page.click(apply)
        run(0, 0)
    assert not errors, errors
    browser.close()
print("OK: enum identity, bilingual composition, reordering, reload, runtime selection and deletion")
