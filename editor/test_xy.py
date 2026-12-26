"""UI-015. Connect paired samples in input order and inspect the original values."""
import re
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
samples = {"X": [2, 1], "Y": [5, 7], "Flat": [3, 3], "Short": [8], "Empty": [], "Empty2": []}
nodes = []
for name, values in samples.items():
    nodes.extend([{"id": name, "op": {"constant": values}},
                  {"id": "out" + name, "op": "display", "inputs": [name]}])
project = {"schema_version": 2, "subgraphs": [], "layout": {}, "graph": {"nodes": nodes}}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def plot(xs, ys):
        return page.evaluate("""([xs,ys]) => {
            const canvas = document.createElement('canvas');
            canvas.width = 900;
            canvas.height = 450;
            const ctx = canvas.getContext('2d');
            const path = [];
            for (const method of ['moveTo','lineTo']) {
                const draw = ctx[method].bind(ctx);
                ctx[method] = (x,y) => { path.push([method,x,y]); draw(x,y); };
            }
            const view = renderXY(canvas, Object.freeze(xs), Object.freeze(ys), 0);
            const pts = xs.map((_, i) => view.point(i));
            if (!pts.every(([x,y]) => Number.isFinite(x) && Number.isFinite(y) &&
                x >= 0 && x <= canvas.width && y >= 0 && y <= canvas.height))
                throw Error("invalid screen point");
            return [pts, path];
        }""", [xs, ys])

    points, path = plot([2, 1], [5, 7])
    first, second = points
    assert first[0] > second[0] and first[1] > second[1]
    assert any(a == ["moveTo", *first] and b == ["lineTo", *second] for a, b in zip(path, path[1:])), path
    points, _ = plot([2, 1, 3, 1], [5, 7, 2, 5])
    assert points[1][0] == points[3][0] < points[0][0] < points[2][0]
    assert points[2][1] > points[0][1] == points[3][1] > points[1][1]
    points, _ = plot([3, 3], [5, 5])
    assert points[0] == points[1]
    points, _ = plot([-1e308, 0, 1e308], [1e308, 0, -1e308])
    assert points[0][0] < points[1][0] < points[2][0]
    assert points[0][1] < points[1][1] < points[2][1]
    # A stroke boundary must never drop a segment on a long path.
    points, path = plot(list(range(1027)), [i % 7 for i in range(1027)])
    segments = [(a[1:], b[1:]) for a, b in zip(path, path[1:]) if b[0] == "lineTo"]
    assert segments[-1026:] == list(zip(points, points[1:]))
    empty, axes = plot([], [])
    assert not empty and axes

    opening = page.locator('.dash-card[data-output="outY"] .xyOpen')
    dialog = page.locator("#xyDialog")
    x_axis = dialog.locator("#xyX")
    y_axis = dialog.locator("#xyY")
    index = dialog.locator("#xyIndex")
    canvas = dialog.locator("#xyCanvas")
    error = dialog.locator("#xyError")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def check(i, x, y):
        assert index.input_value() == str(i)
        text = dialog.locator("#xyValue").text_content()
        assert re.findall(r"-?\d+", text)[-2:] == [str(x), str(y)], text
        assert not error.text_content().strip() and canvas.is_visible()
        assert snapshot() == before

    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '軌跡 / Path')", project)
        page.click("#front")
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {"out" + k: v for k, v in samples.items()}
        before = snapshot()
        opening.click()
        dialog.wait_for()
        assert y_axis.input_value() == "outY"
        x_axis.select_option("outX")
        check(0, 2, 5)
        index.press("ArrowRight")
        check(1, 1, 7)
        x_axis.select_option("outShort")
        assert error.is_visible() and error.inner_text().strip()
        messages.add(error.inner_text())
        assert snapshot() == before
        x_axis.select_option("outEmpty")
        y_axis.select_option("outEmpty2")
        assert not error.text_content().strip() and canvas.is_visible()
        assert not index.is_visible() or index.is_disabled()
        assert snapshot() == before
        x_axis.select_option("outFlat")
        y_axis.select_option("outY")
        index.press("Home")
        check(0, 3, 5)
        x_axis.select_option("outX")
        index.press("End")
        check(1, 1, 7)
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        page.click("#diagram")

    # Force a multi-frame path and switch axes while its first chunk is visible.
    page.evaluate("""() => {
        load({schema_version:2,subgraphs:[],layout:{},graph:{nodes:[]}},'long');
        const card = el(document.body,'div');
        const series = Array.from({length:20001}, (_,i)=>i);
        addXY(card,{id:'a'},{a:series,b:[4,5]},[{id:'a'},{id:'b'}], d=>d.id);
        card.querySelector('.xyOpen').click();
        if (!$('xyIndex').disabled || !$('xyValue').textContent.includes('Drawing')) throw Error('not incremental');
        for (const id of ['xyX','xyY']) {
            $(id).value='b';
            $(id).dispatchEvent(new Event('change'));
        }
    }""")
    page.evaluate("() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))")
    assert index.is_enabled() and index.get_attribute("max") == "1"
    assert "X 4" in page.inner_text("#xyValue") and "Y 4" in page.inner_text("#xyValue")
    page.keyboard.press("Escape")
    dialog.wait_for(state="hidden")
    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en XY, input order, flat and extreme ranges, empty axes, mismatch, recovery and no edits")
