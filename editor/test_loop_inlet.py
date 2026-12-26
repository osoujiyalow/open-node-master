"""Append a fixed parent input to an expanded For or While in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def nodes(graph):
    return {n["id"]: n for n in graph["graph"]["nodes"]}


def verify_added(before, after, kind, source):
    old, new = nodes(before), nodes(after)
    assert old.keys() == new.keys()
    assert new["next"]["inputs"] == old["next"]["inputs"] + [source]
    assert new["next"]["op"] == old["next"]["op"]
    assert new["out"]["inputs"] == ["next"]
    original, = before["subgraphs"]
    body, = after["subgraphs"]
    assert (original["id"], original["version"]) == (body["id"], body["version"])
    assert body["output"] == "next"
    assert body.get("stop") == ("done" if kind == "while" else None)
    previous, current = nodes(original), nodes(body)
    assert current.keys() == previous.keys() | {source}
    for key, n in previous.items():
        assert current[key]["op"] == n["op"]
        assert current[key].get("inputs", []) == n.get("inputs", [])
    # For counts the first parent pin. While supplies the iteration index internally.
    index = len(old["next"]["inputs"]) + (kind == "while")
    param = current[source]["op"]["param"]
    assert (param["index"], param["ty"]) == (index, "number")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def run(expected):
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": expected}, page.inner_text("#report")

    def reject_invalid_sources(spare):
        # Temporary edges exercise transitive data and ordering dependencies.
        # Each rejected edit must throw before touching the document or history.
        for case in ["self", "downstream", "after", "duplicate", "shared", "wrong_type"]:
            message = page.evaluate("""([reason, spare]) => {
                const owner = node("next"), list = nodes(), length = list.length;
                const source = {self: "next", downstream: "later", after: "ordered",
                                duplicate: "one", shared: spare, wrong_type: "bad"}[reason];
                if (reason === "downstream") {
                    list.push({id:"sum", op:"add", inputs:["next","one"]});
                    list.push({id:"later", op:"add", inputs:["sum","one"]});
                }
                if (reason === "wrong_type") {
                    list.push({id:"flag", op:{constant:true}});
                    list.push({id:"bad", op:"greater", inputs:["flag", "one"]});
                }
                if (reason === "after")
                    list.push({id:"ordered", op:{constant:9}, after:["next"]});
                if (reason === "shared") list.push({...clone(owner), id:"also"});
                const snapshot = () => str([project, undo.length, redo.length, dirty]);
                const before = snapshot();
                try {
                    addFixedLoopInput(owner, source);
                    return null;
                } catch (error) {
                    if (before !== snapshot() || error.constructor !== Error) throw error;
                    return error.message;
                } finally {
                    list.length = length;
                }
            }""", [case, spare])
            assert message, case

    parent = page.locator('#nodes [data-id="next"]')
    inlet = parent.locator("button.loopInlet")
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        for kind, source in [("for", "limit"), ("while", "count")]:
            page.select_option("#example", label="wrap_loop")
            run(3)
            parent.click()
            if kind == "while":
                page.click('#nodes [data-id="done"]', modifiers=["Shift"])
            parent.click(button="right")
            page.click(f'#menu [data-action="wrap-{kind}"]')
            page.select_option("#loopWrapState", value="initial")
            if kind == "for":
                page.select_option("#loopWrapCount", value="count")
            else:
                page.select_option("#loopWrapStop", value="done")
                page.fill("#loopWrapLimit", "3")
            page.click("#loopWrapApply")
            page.wait_for_selector("#loopWrapDialog", state="hidden")
            run(5)
            before = page.evaluate("project")
            assert page.evaluate("expandedLoop === node('next')")
            reject_invalid_sources(source)
            assert page.evaluate("project") == before
            assert page.evaluate("[undo.length, redo.length]") == [1, 0]

            pin = page.locator(f'#nodes [data-id="{source}"] .pin.out')
            if language == "ja":
                pin.click()
                assert page.evaluate("wire") == source
                inlet.click()
            else:
                pin.drag_to(inlet)
            assert page.evaluate("wire") is None
            after = page.evaluate("project")
            verify_added(before, after, kind, source)
            index = len(nodes(before)["next"]["inputs"])
            assert parent.locator(f'.pin.connected[data-index="{index}"]').is_visible()
            assert page.evaluate("[undo.length, redo.length]") == [2, 0]
            run(5)
            page.click("#undo")
            assert page.evaluate("project") == before
            run(5)
            page.click("#redo")
            assert page.evaluate("project") == after
            run(5)

            with page.expect_download() as saved:
                page.click("#save")
            data = saved.value.path().read_bytes()
            verify_added(before, json.loads(data), kind, source)
            name = f"固定入力-{language}-{kind}"
            page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                           "buffer": data})
            page.wait_for_function("expected => !job && name === expected", arg=name)
            verify_added(before, page.evaluate("project"), kind, source)
            run(5)

            # Use the new parameter in place of one. A one-iteration While
            # distinguishes the new increment of 3 from three increments of 1.
            parent.dblclick()
            page.wait_for_selector("#frameApply")
            assert page.evaluate("node('next').inputs") == ["initial", "one"]
            page.click(f'#nodes [data-id="{source}"] .pin.out')
            page.click('#nodes [data-id="next"] .pin[data-index="1"]')
            assert page.evaluate("node('next').inputs") == ["initial", source]
            if kind == "while":
                page.fill("#frameMax", "1")
                page.click("#frameApply")
                assert page.input_value("#frameMax") == "1"
            page.click("#frameBack")
            run(14 if kind == "for" else 5)

            # Neither an unresolved data edge nor a dangling order edge may
            # silently become connected when the new parameter gets an ID.
            page.evaluate("""([doc, source]) => {
                doc.subgraphs[0].graph.nodes.push({
                    id:"draft", op:"add", inputs:[source,"initial"], after:["arg1"]
                });
                load(doc, "未解決の配線");
            }""", [before, source])
            parent.locator("button.loopExpand").click()
            new_id = page.evaluate("src => addFixedLoopInput(node('next'), src)", source)
            body = nodes(page.evaluate("project.subgraphs[0]"))
            assert source not in body and "arg1" not in body
            assert body["draft"]["inputs"] == [source, "initial"]
            assert body["draft"]["after"] == ["arg1"]
            assert body[new_id]["op"]["param"]["ty"] == "number"
            assert page.evaluate("node('next').inputs.at(-1)") == source

    assert not errors, errors
    browser.close()
    print("OK: ja/en For and While inlets, cycles, duplicate, shared body, undo/redo and save")
