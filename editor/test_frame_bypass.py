"""Keep unrelated automatic wires orthogonal and clear of an expanded structure."""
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


def fixture(links):
    # With the case expanded at the origin its right edge moves from 174 to
    # 470. Express each unrelated wire as two pin centers *after* expansion.
    nodes = [
        {"id": "mode", "op": {"constant": "測定"}},
        {"id": "frame", "op": {"case": {"arms": {"測定": 7}, "default": 0}},
         "inputs": ["mode"]},
    ]
    layout = {"mode": {"x": -400, "y": 180}, "frame": {"x": 0, "y": 0}}
    for source, target, x, y, u, v in links:
        if source not in layout:
            nodes.append({"id": source, "op": {"constant": 42}})
            layout[source] = {"x": x - 174, "y": y - 46}
        nodes.append({"id": target, "op": "display", "inputs": [source]})
        layout[target] = {"x": u - (470 - 174) if u >= 470 else u, "y": v - 46}
    return {"schema_version": 2, "graph": {"nodes": nodes}, "subgraphs": [],
            "layout": {"onm3": {"main": layout}}}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1600, "height": 1000})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)
    toggle = page.locator('#nodes [data-id="frame"] .caseExpand')
    junction = page.locator('#wires .wireJunction[data-source="signal"]')

    def wire(target):
        return page.locator(f'#wires path[data-target="{target}"][data-input-index="0"]')

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def save():
        with page.expect_download() as download:
            page.click("#save")
        return download.value.path().read_bytes()

    def route(target):
        return wire(target).get_attribute("d")

    def check(link):
        source, target, x, y, u, v = link
        edge = wire(target)
        assert edge.get_attribute("data-source") == source
        assert not edge.evaluate("p => p.classList.contains('routed')")
        svg = route(target)
        assert svg.startswith("M") and "L" in svg and "C" not in svg and "Q" not in svg, svg
        points = [tuple(map(float, pair.split())) for pair in svg[1:].split("L")]
        assert points[0] == (x, y) and points[-1] == (u, v), points
        for (a, b), (c, d) in zip(points, points[1:]):
            assert a == c or b == d, points
            # Even a short clipping of the corner is a failure.
            assert max(a, c) <= 0 or min(a, c) >= 470 or max(b, d) <= 0 or min(b, d) >= 246, points
        return points

    def expand(doc):
        page.evaluate("doc => load(doc, '枠の迂回')", doc)
        before = snapshot()
        saved = save()
        toggle.click()
        assert page.evaluate("""() => {
            const frame = document.querySelector('#nodes [data-id="frame"]');
            return frame.offsetLeft === 0 && frame.offsetTop === 0 &&
                   frame.offsetWidth === 470 && frame.offsetHeight === 246;
        }""")
        return before, saved

    def run(links):
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {item[1]: 42 for item in links}, page.inner_text("#report")

    # The original cubic left y=40 before reaching the frame's left side.
    # The ordinary right-angle path instead turns at x=135, inside the case.
    cross = ("source", "high", -300, 40, 570, -360)
    # The normal midpoint of both vertical segments is x=-3. Blindly splitting
    # the lanes by +/-6 would move the second one into the frame at x=3.
    lanes = [("a", "first", -576, 36, 570, -450),
             ("b", "second", -576, 160, 570, -300)]
    fork = [("signal", "straight", -426, -144, -240, -144),
            ("signal", "lower", -426, -144, -240, -28)]

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        expect(page.locator("html")).to_have_attribute("lang", language)
        before, saved = expand(fixture(fork))
        for link in fork:
            check(link)
        expect(junction).to_have_count(1)
        assert junction.evaluate("p => [p.cx.baseVal.value,p.cy.baseVal.value]") == [-333, -144]
        assert not page.locator("#wires .frameDetour").count()
        page.click("#out")
        run(fork)
        expect(junction).to_have_count(1)
        for link in fork:
            check(link)
        toggle.click()
        expect(junction).to_have_count(1)
        assert snapshot() == before and save() == saved

        before, saved = expand(fixture([cross]))
        check(cross)
        assert wire("high").evaluate("p => p.classList.contains('frameDetour')")
        run([cross])
        check(cross)
        toggle.click()
        assert not page.locator("#wires .frameDetour").count()
        assert snapshot() == before and save() == saved

        before, saved = expand(fixture(lanes))
        paths = [check(item) for item in lanes]
        # Overlapping segments of different producers must stay distinguishable.
        verticals = [[(a, min(b,d), max(b,d)) for (a,b),(c,d) in zip(path, path[1:]) if a == c]
                     for path in paths]
        for x, top, bottom in verticals[0]:
            for u, start, end in verticals[1]:
                assert x != u or bottom <= start or end <= top, paths
        expect(page.locator("#wires .wireJunction")).to_have_count(0)
        run(lanes)
        for link in lanes:
            check(link)
        assert snapshot() == before and save() == saved

        manual = fixture([cross])
        manual["layout"]["wireRoutes"] = {"main": {'["source","high",0]': [{"x": 123, "y": 66}]}}
        before, saved = expand(manual)
        assert "L123 66" in route("high")
        assert wire("high").evaluate("p => p.classList.contains('routed') && !p.classList.contains('frameDetour')")
        run([cross])
        assert snapshot() == before and save() == saved

    assert not errors, errors
    browser.close()
    print("OK: ja/en unrelated wires, branch point, frame bypass, lane clearance, manual route and save")
