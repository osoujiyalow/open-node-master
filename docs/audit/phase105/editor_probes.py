"""Reproduce UI findings on the Phase 10 HTML built by editor/build.py."""
import json
from pathlib import Path
import shutil
from playwright.sync_api import sync_playwright

page = Path(__file__).resolve().parents[3]/"target/ONM-Phase10.html"
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    a = browser.new_page(offline=True, viewport={"width":1440,"height":900})
    a.set_default_timeout(30000)
    a.set_content(page.read_text(encoding="utf8"),timeout=60000)
    a.on("dialog",lambda d:d.accept("個数") if d.type=="prompt" else d.accept())
    checks = a.evaluate("""() => {
      load({schema_version:2,graph:{nodes:[]},layout:{},subgraphs:[]},'test')
      add('constant',20,30); add('constant',20,30)
      const snapshot=str(project), ids=nodes().map(n=>n.id)
      add('missing-operation',20,30)
      const same=str(project)===snapshot
      travel(undo,redo);travel(redo,undo)
      const restored=str(project)===snapshot
      travel(undo,redo);add('display',50,30)
      const empty=redo.length===0, before=str(project)
      scale=2;dx=10;dy=20
      $('canvas').dispatchEvent(new PointerEvent("pointerdown",{clientX:5,clientY:5}))
      window.dispatchEvent(new PointerEvent("pointermove",{clientX:10,clientY:2}))
      window.dispatchEvent(new PointerEvent("pointerup"))
      return {ids,same,restored,empty,dx,dy,unchanged:before===str(project)}
    }""")
    a.evaluate("load(clone(examples.synchronized),'sync')")
    a.click("#check")
    a.wait_for_function("!job")
    checks["valid_before"] = a.evaluate("result?.valid")
    a.evaluate("selected=new Set(['count']);extract()")
    checks["new_param"] = a.evaluate("defs().at(-1).graph.nodes.find(n=>n.op.param).op.param.ty")
    a.click("#check")
    a.wait_for_function("!job")
    checks["after"] = a.inner_text("#report")
    print(json.dumps(checks, ensure_ascii=False, indent=2))
    browser.close()
