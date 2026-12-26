"""ED-004–007: inspect producer type cues on the parent diagram and expanded SVGs."""
from pathlib import Path
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)

# Same IDs, different types. Looking every producer up in Main would color
# every inner wire incorrectly, including the two numeric array branches.
main = {"a": "number", "b": "bool", "c": "text", "d": "array"}
inner = {"a": "text", "b": "array", "c": "number", "d": "bool"}
values = {"number": 2, "bool": True, "text": "測定開始", "array": [1, 2]}
labels = {"number": ("数値", "Number"), "bool": ("真偽値", "Boolean"),
          "text": ("文字列", "Text"), "array": ("数値配列", "Numeric array")}
colors = {"number": "rgb(33, 103, 176)", "bool": "rgb(32, 128, 63)", "text": "rgb(176, 50, 120)"}


def constants(types):
    return [{"id": key, "op": {"constant": values[ty]}} for key, ty in types.items()]


def fixture(kind):
    ref = {"id": "step", "version": 2}
    body = constants(inner) + [
        {"id": "joined", "op": "concat", "inputs": ["a", "a"]},
        {"id": "length", "op": "size", "inputs": ["b"]},
        {"id": "total", "op": "sum", "inputs": ["b"]},
        {"id": "twice", "op": "add", "inputs": ["c", "c"]},
        {"id": "bools", "op": "bool_and", "inputs": ["d", "d"]},
        {"id": "ordered", "op": {"constant": 1}},
        {"id": "next", "op": "add", "inputs": ["state", "twice"], "after": ["ordered"]},
    ]
    step = {**ref, "graph": {"nodes": body}, "output": "next"}
    definitions = [step]
    if kind in ("branch", "text_branch"):
        body.append({"id": "state", "op": {"constant": 2}})
        other = {"id": "step", "version": 1}
        definitions.insert(0, {**other, "output": "a", "graph": {"nodes": [
            {"id": "a", "op": {"constant": 0}}]}})
        if kind == "branch":
            spec, inputs = {"when_true": ref, "when_false": other}, ["b"]
        else:
            spec, inputs = {"arms": {"測定開始": ref, "停止": other}, "default": other}, ["c"]
    else:
        body.append({"id": "state", "op": {"param": {"index": 0, "ty": "number"}}})
        spec, inputs = {"steps": [ref]}, ["a"]
        if kind != "sequence":
            body.append({"id": "i", "op": {"param": {"index": 1, "ty": "number"}}})
            spec = {"body": ref}
            if kind == "for_loop":
                inputs = ["a", "a"]
            else:
                step["stop"] = "bools"
                spec["max_iterations"] = 3
    graph = constants(main)
    for key in main:
        for n in (1, 2):
            graph.append({"id": f"show{key}{n}", "op": "display", "inputs": [key]})
    graph += [{"id": "ordered", "op": {"constant": "順序"}},
              {"id": "owner", "op": {kind: spec}, "inputs": inputs},
              {"id": "out", "op": "display", "inputs": ["owner"], "after": ["ordered"]}]
    return {"schema_version": 2, "graph": {"nodes": graph}, "subgraphs": definitions, "layout": {}}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes .node[data-id="owner"]')
    stage = owner.locator(".loopDiagramStage, .branchDiagram")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def inspect(svg, types):
        # Test resolved CSS rather than just the attributes set by the renderer.
        marks = svg.evaluate("""s => [...s.querySelectorAll("path, circle.wireJunction")].map(el => {
            const style = getComputedStyle(el);
            return {source:el.dataset.source, type:el.dataset.wireKind, array:el.dataset.wireArray,
                order:el.classList.contains("order"), dot:el.classList.contains("wireJunction"),
                color:el.tagName === "circle" ? style.fill : style.stroke,
                width:parseFloat(style.strokeWidth), title:el.querySelector("title")?.textContent};
        })""")
        order, = [m for m in marks if m["order"]]
        assert order.get("type") is None and order.get("array") is None, order
        assert not any(m["dot"] and m.get("source") == "ordered" for m in marks)
        for key, ty in types.items():
            kind = "number" if ty == "array" else ty
            width = 4.5 if ty == "array" else 2.5
            label = labels[ty][int(lang == "en")]
            matching = [m for m in marks if m.get("source") == key and not m["order"]]
            assert any(m["dot"] for m in matching), (region, key, matching)
            assert sum(not m["dot"] for m in matching) >= 2, matching
            for m in matching:
                assert m.get("type") == kind and m["color"] == colors[kind], (region, key, m)
                if m["dot"]:
                    continue
                assert m["width"] == width, m
                assert m.get("array") == ("true" if ty == "array" else None), m
                if types is inner:
                    assert label in (m.get("title") or ""), (region, key, m)
            if types is main:
                pin = page.locator(f'#nodes .node[data-id="{key}"] > .pin.out')
            elif region.endswith("_loop"):
                pin = stage.locator(f'.innerOutput[data-body-id="{key}"]')
            else:
                continue
            assert label in pin.get_attribute("title")
        if types is inner:
            # These edges come from an operation and from the loop/step parameter.
            for key in ("twice", "state"):
                link, = [m for m in marks if m.get("source") == key and not m["dot"]]
                assert link.get("type") == "number" and link["width"] == 2.5, link
                assert labels["number"][int(lang == "en")] in link.get("title", ""), link

    for region, toggle in (("for_loop", "loop"), ("while_loop", "loop"),
                           ("branch", "branch"), ("text_branch", "branch"), ("sequence", "sequence")):
        page.evaluate("doc => load(doc, '配線型 / Wire types')", fixture(region))
        before = snapshot()
        owner.locator("." + toggle + "Expand").click()
        if region == "sequence":
            owner.locator('.sequencePreview[data-step="0"]').click()
        for lang in ("ja", "en"):
            if lang == "en":
                page.click("#lang")
            expect(page.locator("html")).to_have_attribute("lang", lang)
            expect(stage).to_be_visible()
            inspect(page.locator("#wires"), main)
            inspect(stage.locator("svg"), inner)
            assert snapshot() == before
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.out") == (10 if region == "for_loop" else 6), page.inner_text("#report")
        inspect(stage.locator("svg"), inner)
        assert snapshot() == before
        page.click("#lang")

    assert not errors, errors
    browser.close()
    print("OK: ja/en inner and parent wire types, arrays, junctions, order exclusion, hints and execution")
