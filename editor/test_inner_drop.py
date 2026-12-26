"""Exercise real palette drops into expanded loops and rejected drops offline."""
from copy import deepcopy
from pathlib import Path
import shutil
import sys

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = (Path(sys.argv[1]) if len(sys.argv) > 1 else
        DEFAULT_HTML)

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    page.select_option("#example", label="early_exit")
    sample = page.evaluate("project")
    loop = page.locator('#nodes [data-id="loop"]')
    stage = loop.locator(".loopDiagramStage")

    def load(doc):
        page.evaluate("doc => load(doc, '追加 / Drop')", doc)
        loop.locator(".loopExpand").click()
        stage.wait_for()

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, scope, frameTrail(), wire, expandedLoop?.id])")

    def blocked():
        before = snapshot()
        stage.evaluate("""s => {
            const dataTransfer = new DataTransfer();
            dataTransfer.setData('application/onm','constant');
            const rect = s.getBoundingClientRect();
            s.dispatchEvent(new DragEvent('drop', {dataTransfer,bubbles:true,cancelable:true,
              clientX:rect.left+rect.width*.8,clientY:rect.top+rect.height*.2}));
        }""")
        assert snapshot() == before

    def drop(kind, scrolled):
        before = page.evaluate("project")
        page.fill("#search", kind)
        source = page.locator(f'#palette button[title~="{kind}"]').first
        source.scroll_into_view_if_needed()
        # Measure local coordinates on the transformed, scrolled stage, not the viewport.
        point = stage.evaluate("""(s,tall) => {
            const view = s.parentElement;
            if (tall) {
                view.scrollTop = 120;
                if (!view.scrollTop) throw Error("Expected vertical scrolling");
            }
            const r=s.getBoundingClientRect(), x=290, y=view.scrollTop+46;
            const clientX=r.left+x*r.width/s.offsetWidth, clientY=r.top+y*r.height/s.offsetHeight;
            if (document.elementFromPoint(clientX,clientY)!==s) throw Error("Drop area is not free");
            return {x,y,clientX,clientY};
        }""", scrolled)
        source.hover()
        page.mouse.down()
        page.mouse.move(point["clientX"], point["clientY"], steps=10)
        page.mouse.move(point["clientX"], point["clientY"])
        page.mouse.up()
        assert page.evaluate("[scope,frameTrail().length,expandedLoop?.id,undo.length,redo.length]") == [0,0,"loop",1,0]
        after = page.evaluate("project")
        assert after["graph"] == before["graph"]
        old, body = before["subgraphs"][0], after["subgraphs"][0]
        assert [body[k] for k in ("output","stop")] == [old[k] for k in ("output","stop")]
        nodes = body["graph"]["nodes"]
        assert nodes[:-1] == old["graph"]["nodes"]
        added = nodes[-1]
        assert added["op"] == ({"constant":0} if kind == "constant" else kind)
        assert not added.get("inputs")
        center = stage.locator('.loopBodyNode[data-body-id="' + added["id"] + '"]').evaluate(
            "b => [b.offsetLeft+b.offsetWidth/2, b.offsetTop+b.offsetHeight/2]")
        assert all(abs(pos-point[key]) <= 4 for key, pos in zip(("x","y"), center)), (point, center)
        page.click("#undo")
        assert page.evaluate("project") == before
        page.click("#redo")
        assert page.evaluate("project") == after

    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        doc = deepcopy(sample)
        parent = doc["graph"]["nodes"]
        owner = next(n for n in parent if n["id"] == "loop")
        if lang == "en":
            owner["op"] = {"while_loop": {"body": owner["op"]["for_loop"]["body"], "max_iterations": 5}}
            owner["inputs"] = ["seed"]
            doc["graph"]["nodes"] = [n for n in parent if n["id"] in ("seed","loop","final")]
            doc["subgraphs"][0]["graph"]["nodes"].extend(
                {"id":f"extra{i}", "op":{"constant":i}} for i in range(10))
        load(doc)
        page.dispatch_event("#search", "compositionstart")
        assert page.evaluate("composing")
        blocked()
        page.dispatch_event("#search", "compositionend")
        page.click('[data-id="seed"] .out')
        assert page.evaluate("wire") == "seed"
        blocked()
        page.keyboard.press("Escape")
        assert page.evaluate("wire") is None
        stage.locator('.innerOutput[data-body-id="state"]').click()
        assert loop.evaluate('n => n.classList.contains("choosingInnerWire")')
        blocked()
        page.keyboard.press("Escape")
        assert not loop.evaluate('n => n.classList.contains("choosingInnerWire")')
        page.click("#out")
        assert page.evaluate("scale") < 1
        drop("constant" if lang == "ja" else "add", lang == "en")

        shared = deepcopy(doc)
        shared["graph"]["nodes"].append({**owner,"id":"second"})
        load(shared)
        assert page.evaluate("loopBodyUses(defs()[0])") == 2
        blocked()
    assert not errors, errors
    browser.close()
    print("OK: palette drops in For and While, zoom, scroll, undo, IME, wire and shared guards")
