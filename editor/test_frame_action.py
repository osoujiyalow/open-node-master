"""DBG-008. Step out of a selected live frame in the offline WASI debugger."""
import shutil

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    dialog = page.locator("#callsDialog")
    pick = dialog.locator("#callsFrame")
    step = dialog.locator("#callsStepOut")

    def load_nested():
        page.evaluate("""() => {
          const doc = clone(examples.typed_call);
          const caller = doc.subgraphs[0];
          const child = {...clone(caller), id:'補正', version:4};
          child.graph.nodes[1].op = "add";
          // Complete an earlier call first so frame IDs differ from stack depths.
          doc.subgraphs = [caller, child];
          doc.graph.nodes.splice(1, 0, {id:'prior', op:{call:ref(child)}, inputs:['seed']});
          doc.graph.nodes[2].inputs = ['prior'];
          const nodes = caller.graph.nodes;
          nodes[1].inputs = ['arg', 'inner'];
          nodes.splice(1, 0, {id:'inner', op:{call:ref(child)}, inputs:['arg']});
          load(doc, '多段呼び出し / Nested calls');
          debugToggle('breakpoint', ref(caller), 'inner');
        }""")

    def paused(frame, node):
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("[dbg.state, dbg.at?.frame, dbg.at?.id]") == ["paused", frame, node], \
            page.evaluate("[dbg.error, dbg.at]")
        assert page.evaluate("!result && !!dbg.worker")

    def enter():
        page.click("#debugStart")
        paused(0, "seed")
        page.click("#debugContinue")
        paused(2, "inner")
        page.click("#debugInto")
        paused(3, "arg")

    def open_history(ids):
        page.click("#callsOpen")
        expect(dialog).to_be_visible()
        if ids:
            expect(step).to_be_enabled()
            expect(pick).to_be_enabled()
            assert pick.evaluate("el => Array.from(el.options, o => Number(o.value))") == ids
            expect(pick).to_have_value(str(ids[0]))
        else:
            expect(step).to_be_disabled()
            expect(pick).to_be_disabled()

    def close():
        page.keyboard.press("Escape")
        dialog.wait_for(state="detached")

    def leave(frame):
        pick.select_option(str(frame))
        step.click()
        dialog.wait_for(state="detached")

    def done():
        page.wait_for_function("dbg.state !== 'running'")
        assert page.evaluate("dbg.state === 'done' && !dbg.worker"), page.evaluate("[dbg.error, dbg.at]")
        assert page.evaluate("result.outputs.out") == {"dtype": "i16", "value": "-16"}
        assert page.evaluate("dbg.calls.map(c => c.status)") == ["succeeded"] * 4
        assert snapshot() == before

    def snapshot():
        return page.evaluate("str([project, name, dirty, undo, redo])")

    labels = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        load_nested()
        before = snapshot()
        enter()
        open_history([3, 2, 0])
        options = pick.locator("option").all_text_contents()
        assert "補正 @4" in options[0] and "計測 @1" in options[1], options
        labels.add((step.inner_text(), options[-1]))
        page.dispatch_event("#callsFrame", "compositionstart")
        step.click()
        expect(dialog).to_be_visible()
        page.dispatch_event("#callsFrame", "compositionend")
        paused(3, "arg")

        # Identical IDs in a reimported snapshot never authorize a resume.
        dialog.locator("#callsFile").set_input_files({
            "name": "履歴.json", "mimeType": "application/json",
            "buffer": page.evaluate("JSON.stringify(dbg.callEvents)").encode("utf-8"),
        })
        expect(dialog.locator("#callsSource")).to_contain_text("履歴.json")
        expect(pick).to_be_disabled()
        expect(step).to_be_disabled()
        step.dispatch_event("click")
        paused(3, "arg")
        page.click("#callsRestore")
        expect(step).to_be_enabled()
        leave(3)
        paused(2, "answer")
        open_history([2, 0])
        leave(0)
        done()
        open_history([])
        close()

        enter()
        open_history([3, 2, 0])
        leave(2)
        paused(0, "out")
        open_history([0])
        leave(0)
        done()

        enter()
        page.evaluate("debugToggle('breakpoint', dbg.at.graph, 'answer')")
        open_history([3, 2, 0])
        leave(2)
        paused(3, "answer")
        open_history([3, 2, 0])
        page.evaluate("debugToggle('breakpoint', dbg.at.graph, 'answer')")
        leave(0)
        done()

        # Advance the live worker while an earlier snapshot is still open.
        enter()
        open_history([3, 2, 0])
        page.evaluate("debugCommand('into')")
        paused(3, "answer")
        step.click()
        expect(step).to_be_disabled()
        paused(3, "answer")
        close()
        page.evaluate("dbg.callsTruncated = true")
        open_history([])
        close()
        page.click("#debugContinue")
        done()

        # DBG-008 acceptance example. Observe 6 before the parent addition fires.
        page.evaluate("""() => {
          const doc = clone(examples.typed_call);
          doc.subgraphs.length = 1;
          const child = doc.subgraphs[0];
          child.graph.nodes[1].op = "add";
          doc.graph.nodes[0].op.constant.value = "3";
          doc.graph.nodes.splice(2, 0, {id:"sum", op:"add", inputs:["invoke","seed"]});
          doc.graph.nodes[3].inputs = ["sum"];
          load(doc, "戻り値 / Returned value");
          debugToggle("breakpoint", ref(child), "arg");
        }""")
        page.click("#debugStart")
        paused(0, "seed")
        page.click("#debugContinue")
        paused(1, "arg")
        open_history([1, 0])
        leave(1)
        paused(0, "sum")
        assert page.evaluate("dbg.at.inputs.map(x => x.value)") == ["6", "3"]
        assert page.evaluate("!dbg.values.has(debugKey(null, 'sum'))")
        page.click("#debugContinue")
        page.wait_for_function("dbg.state === 'done'")
        assert page.evaluate("result.outputs.out.value") == "9"

    assert len(labels) == 2
    assert not errors, errors
    browser.close()
    print("OK: ja/en frame selection, nested returns, main, breakpoints, stale/IME and import guards")
