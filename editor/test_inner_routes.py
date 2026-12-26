"""Inspect the actual SVGs inside expanded loops and conditional branches offline."""
import json
from pathlib import Path
import re
import shutil
import sys

from playwright.sync_api import expect, sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)


def fixture(kind, reverse):
    ref = {"id": "step", "version": 1}
    state = {"id": "state", "op": {"constant": 3}}
    # One short and one long edge leave 加算値. The order-only dependency
    # from state to final must not turn its single data edge into a fan-out.
    inner = [
        state, {"id": "加算値", "op": {"constant": 1}},
        {"id": "sum", "op": "add", "inputs": ["state", "加算値"]},
        {"id": "final", "op": "add", "inputs": ["sum", "加算値"], "after": ["state"]},
    ]
    body = {**ref, "output": "final", "graph": {"nodes": inner}}
    layout = {}
    definitions = [body]
    if kind.endswith("_loop"):
        state["op"] = {"param": {"index": 0, "ty": "number"}}
        inner.insert(1, {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}})
        spec = {"body": ref}
        main = [{"id": "加算値", "op": {"constant": 3}}]
        inputs = ["加算値"]
        if kind == "for_loop":
            main.append({"id": "count", "op": {"constant": 3}})
            inputs.insert(0, "count")
        else:
            spec["max_iterations"] = 3
            body["stop"] = "done"
            inner.append({"id": "done", "op": {"constant": True}})
        if reverse:
            # Invert the last two columns. sum must now feed a card on its left.
            layout["loopPositions"] = {json.dumps(ref, separators=(",", ":")): {
                "sum": {"x": 257, "y": 70}, "final": {"x": 134, "y": 114}}}
    else:
        unused = {"id": "unused", "version": 1}
        definitions.append({**unused, "output": "zero", "graph": {"nodes": [
            {"id": "zero", "op": {"constant": 0}}]}})
        text = kind == "text_branch"
        spec = ({"arms": {"測定開始": ref, "停止": unused}, "default": unused} if text
                else {"when_true": ref, "when_false": unused})
        main = [{"id": "加算値", "op": {"constant": "測定開始" if text else True}}]
        inputs = ["加算値"]
    main += [{"id": "owner", "op": {kind: spec}, "inputs": inputs},
             {"id": "out", "op": "display", "inputs": ["owner"]}]
    return {"schema_version": 2, "layout": layout, "graph": {"nodes": main}, "subgraphs": definitions}


def vertices(d):
    tokens = re.findall(r"[A-Za-z]|-?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?", d)
    points = []
    while tokens:
        cmd = tokens.pop(0)
        assert cmd in ("M", "L", "H", "V"), d
        x = points[-1][0] if cmd == "V" else float(tokens.pop(0))
        y = points[-1][1] if cmd == "H" else float(tokens.pop(0))
        if points:
            assert x == points[-1][0] or y == points[-1][1], d
        points.append((x, y))
    assert len(points) >= 2 and points[0][0] < points[1][0] and points[-2][0] < points[-1][0], d
    return points


def check_clearance(path, boxes, source, target):
    # Endpoints and bends alone miss a segment that crosses a whole card.
    # A segment along its border is allowed. All coordinates are stage-local.
    for key, (x, y, width, height) in boxes.items():
        if key in (source, target):
            continue
        for a, b in zip(path, path[1:]):
            left, right = sorted((a[0], b[0]))
            top, bottom = sorted((a[1], b[1]))
            crosses = left < x + width and right > x and top < y + height and bottom > y
            assert not crosses, (source, target, a, b, key, boxes[key])


def on_line(point, path):
    x, y = point
    return any(min(x0, x1) - .01 <= x <= max(x0, x1) + .01 and
               min(y0, y1) - .01 <= y <= max(y0, y1) + .01
               for (x0, y0), (x1, y1) in zip(path, path[1:]))


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes .node[data-id="owner"]')
    stage = owner.locator(".loopDiagramStage, .branchDiagram")
    paths = stage.locator("svg path[data-index]")
    dots = stage.locator("svg .wireJunction[data-source]")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out": 9 if kind == "for_loop" else 5}, page.inner_text("#report")

    def inspect():
        expect(paths).to_have_count(4)
        order = stage.locator("svg path.order")
        expect(order).to_have_count(1)
        expect(order).to_have_attribute("data-source", "state")
        expect(order).to_have_attribute("data-target", "final")
        assert order.get_attribute("data-index") is None
        expect(page.locator("#wires .wireJunction")).to_have_count(0)
        boxes = stage.evaluate("""s => Object.fromEntries(
            [...s.querySelectorAll(".loopBodyNode, .branchBodyNode")].map(b =>
              [b.dataset.bodyId, [b.offsetLeft, b.offsetTop, b.offsetWidth, b.offsetHeight]]))""")
        if reverse:
            assert boxes["sum"][:2] == [257, 70] and boxes["final"][:2] == [134, 114]
        links = {}
        for src, dst, idx, d in paths.evaluate_all("""els => els.map(e => [
          e.dataset.source, e.dataset.target, Number(e.dataset.index), e.getAttribute("d")])"""):
            path = vertices(d)
            check_clearance(path, boxes, src, dst)
            links[(src, dst, idx)] = path
            x, y, w, h = boxes[src]
            u, v, _, height = boxes[dst]
            assert path[0] == (x + w, y + h / 2), path
            assert path[-1][0] == u and v < path[-1][1] < v + height, path
            if kind.endswith("_loop"):
                pin = stage.locator(f'.innerOutput[data-body-id="{src}"]')
                center = pin.evaluate("p => [p.offsetLeft + p.offsetWidth/2, p.offsetTop + p.offsetHeight/2]")
                assert all(abs(a-b) <= 1 for a, b in zip(center, path[0]))
        for src, dst in (("state", "sum"), ("sum", "final")):
            first, second = links[src, dst, 0], links["加算値", dst, 1]
            assert first[-1][1] < second[-1][1]
        if reverse:
            back = links["sum", "final", 0]
            assert back[0][0] > back[-1][0]
        expect(dots).to_have_count(1)
        expect(dots).to_have_attribute("data-source", "加算値")
        expect(dots).to_be_visible()
        point = dots.evaluate("el => [el.cx.baseVal.value, el.cy.baseVal.value]")
        for target in ("sum", "final"):
            assert on_line(point, links["加算値", target, 1]), (point, links)
        return links, point

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", lang)
        for kind in ("for_loop", "while_loop", "branch", "text_branch"):
            loop = kind.endswith("_loop")
            for reverse in ((False, True) if loop else (False,)):
                page.evaluate("doc => load(doc, '内部配線')", fixture(kind, reverse))
                run()
                baseline = save()
                before = snapshot()
                owner.locator(".loopExpand" if loop else ".branchExpand").click()
                geometry = inspect()
                page.click("#out")
                assert inspect() == geometry
                if not loop:
                    choice = owner.locator(".branchChoice")
                    choice.select_option(index=1)
                    expect(dots).to_have_count(0)
                    expect(paths).to_have_count(0)
                    run()
                    choice.select_option(index=0)
                    assert inspect() == geometry
                run()
                assert inspect() == geometry
                assert snapshot() == before
                assert save() == baseline

    # A card at the four-pixel margin must leave a real bend before
    # the outer rail. A zero-length segment creates a false junction.
    for flip in (False, True):
        data = page.evaluate("""flip => {
          const blocks = [[143,203],[43,86],[154,53],[24,205],[202,127],[259,191]]
            .map(([x,y],i) => ({x,y:flip ? 236-y : y,child:{id:String(i)},col:[0,0,1,1,2,0][i]}));
          const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
          const links = blocks.slice(1,3).map((target,i) =>
            ({source:blocks[0],target,i:flip ? 1-i : i,count:2,order:false}));
          drawDiagramLinks(svg,links,100,54,236,blocks);
          return {paths:[...svg.querySelectorAll("path")].map(p=>p.getAttribute("d")),
            dots:svg.querySelectorAll("circle").length,
            boxes:blocks.map(b=>[b.x,b.y-27,100,54])};
        }""", flip)
        assert data["dots"] == 1, data
        for d in data["paths"]:
            points = vertices(d)
            assert all(a != b for a,b in zip(points, points[1:])), d
            assert all(2 <= y <= 234 for _,y in points), d
            check_clearance(points, dict(enumerate(data["boxes"])), None, None)
    # Both wires take thousands of common bends before their split.
    page.evaluate("""n=>{
      const ref={id:"step",version:1}, h=(n+1)*58+4
      const inner=[
        {id:"state",op:{param:{index:0,ty:"number"}}},
        {id:"i",op:{param:{index:1,ty:"number"}}},
        ...Array.from({length:n-1},(_,i)=>({id:"z"+i,op:{constant:0}})),
        {id:"target",op:"add",inputs:["state","state"]}
      ]
      const layout={state:{x:11,y:h-57},target:{x:235,y:4}}
      for(let i=1;i<=n;i++)layout[inner[i].id]={x:90,y:4+(i-1)*58}
      load({schema_version:2,graph:{nodes:[
        {id:"seed",op:{constant:2}},
        {id:"owner",op:{for_loop:{body:ref}},inputs:["seed","seed"]},
        {id:"out",op:"display",inputs:["owner"]}
      ]},subgraphs:[{...ref,output:"target",graph:{nodes:inner}}], layout:{loopPositions:{[JSON.stringify(ref)]:layout}}},"stress")
    }""",1022)
    page.click("#run")
    page.wait_for_function("!job")
    assert page.evaluate("result?.outputs") == {"out": 8}
    owner.locator(".loopExpand").click()
    expect(stage.locator(".innerOutput")).to_have_count(1024)
    expect(paths).to_have_count(2)
    expect(dots).to_have_count(1)
    expect(dots).to_have_attribute("data-source", "state")
    assert paths.first.get_attribute("d").count("H") > 2000

    assert not errors, errors
    browser.close()
    print("OK: ja/en inner orthogonal paths, endpoints, order edges, junctions, card clearance, run and save")
