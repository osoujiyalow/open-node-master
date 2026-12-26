"""Exercise expanded loop output controls in the offline bilingual editor."""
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
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    owner = page.locator('#nodes [data-id="loop"]')
    toggle = owner.locator(".loopExpand")
    history = owner.locator(".loopHistoryButton")
    collect = owner.locator(".loopCollectButton")
    dialog = page.locator("#collectionDialog")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def expand(expected):
        assert toggle.get_attribute("aria-expanded") == "false"
        assert not history.is_visible() and not collect.is_visible()
        owner.locator(".nodeTitle").click(button="right")
        page.wait_for_selector("#menu")
        available = tuple(page.is_visible(f'#menu [data-action="{action}"]')
                          for action in ("loop-history", "collect-values"))
        assert available == expected, available
        page.keyboard.press("Escape")
        toggle.click()
        assert toggle.get_attribute("aria-expanded") == "true"
        assert (history.is_visible(), collect.is_visible()) == available

    def run():
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs"), page.inner_text("#report")
        return page.evaluate("result.outputs")

    for lang, labels in [("ja", ("履歴", "収集")), ("en", ("History", "Collect"))]:
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="early_exit")
        expand((True, True))
        assert (history.text_content(), collect.text_content()) == labels
        for button in (history, collect):
            assert button.get_attribute("title")
            assert button.get_attribute("aria-label") == button.get_attribute("title")
        assert collect.get_attribute("aria-haspopup") == "dialog"
        before = snapshot()
        owner.locator(".pin.out").click()
        assert history.is_disabled() and collect.is_disabled()
        history.click(force=True)
        assert page.evaluate("wire") == "loop"
        page.keyboard.press("Escape")
        assert page.evaluate("wire") is None
        assert history.is_enabled() and collect.is_enabled()
        assert snapshot() == before
        selection = page.evaluate("[...selected]")
        page.dispatch_event("#search", "compositionstart")
        history.click()
        collect.click()
        assert page.evaluate("[...selected]") == selection
        assert not dialog.is_visible()
        assert snapshot() == before
        page.dispatch_event("#search", "compositionend")

        # Existing history is selected without creating duplicate nodes.
        history.click()
        assert page.evaluate("[...selected]") == ["history"]
        assert snapshot() == before
        collect.click()
        dialog.wait_for(state="visible")
        page.select_option("#collectionValue", value="next")
        page.select_option("#collectionAccept", value="done")
        page.click("#collectionApply")
        dialog.wait_for(state="hidden")
        nodes = page.evaluate("project.graph.nodes")
        added, = [node for node in nodes if node["op"] == {"collect": {"accept": "done"}}]
        assert added["inputs"] == ["loop"]
        display, = [node for node in nodes if node["op"] == "display"
                    and node["inputs"] == [added["id"]]]
        assert run() == {"history": [3, 4, 5], "completed": 3, "final": 5, display["id"]: [5]}

        # Use top-level Boolean loops so While cannot pass solely due to nested scope.
        for kind in ("for", "while"):
            page.evaluate("""kind => {
                const body = {id:"flip", version:1};
                const op = kind === "for" ? {for_loop:{body}} :
                    {while_loop:{body,max_iterations:3}};
                load({schema_version:2,layout:{},graph:{nodes:[
                    {id:"count",op:{constant:3}}, {id:"seed",op:{constant:false}},
                    {id:"loop",op,inputs:kind === "for" ? ["count","seed"] : ["seed"]},
                    {id:"out",op:"display",inputs:["loop"]}
                ]},subgraphs:[{...body,output:"next",stop:"next",graph:{nodes:[
                    {id:"state",op:{param:{index:0,ty:"bool"}}},
                    {id:"i",op:{param:{index:1,ty:"number"}}},
                    {id:"next",op:"bool_not",inputs:["state"]}
                ]}}]}, kind);
            }""", kind)
            expand((False, kind == "for"))
            assert run() == {"out": True}
    assert not errors, errors
    browser.close()
    print("OK: expanded For outputs, While exclusion, IME, Japanese and English")
