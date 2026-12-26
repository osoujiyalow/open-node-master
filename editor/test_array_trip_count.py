"""Choose strict or shortest matching for a dot product in the offline editor."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def by_id(doc):
    return {n["id"]: n for n in doc["graph"]["nodes"]}


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def run(expected):
        page.click("#run")
        page.wait_for_function("!job")
        if expected is None:
            assert page.locator("#report.error").count(), page.inner_text("#report")
            assert "ARRAY_LENGTH_MISMATCH" in page.inner_text("#report")
            assert page.evaluate("result?.outputs") is None
        else:
            assert not page.locator("#report.error").count(), page.inner_text("#report")
            assert page.evaluate("result?.outputs?.out") == expected, page.inner_text("#report")

    def load(name, raw):
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": raw})
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def use_shortest():
        page.click('#nodes [data-id="count"]')
        assert not page.is_checked("#tripShortest")
        page.check("#tripShortest")
        page.click("#panel .primary")
        assert page.evaluate("node('count').op.array_trip_count.shortest") is True

    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        page.select_option("#example", label="array_pairs")
        original = page.evaluate("project")
        assert by_id(original)["count"]["inputs"] == ["a", "b"]
        assert page.evaluate("typeOf(current(), 'count')") == "number"
        run(200)

        page.click('#nodes [data-id="b"]')
        page.fill("#constantValue", "[10,20]")
        page.click("#panel .primary")
        strict = page.evaluate("project")
        assert by_id(strict)["b"]["op"]["constant"] == [10, 20]
        run(None)
        assert page.evaluate("project") == strict

        use_shortest()
        shortest = page.evaluate("project")
        assert by_id(shortest)["count"]["inputs"] == ["a", "b"]
        assert shortest["subgraphs"] == original["subgraphs"]
        run(80)
        page.click("#undo")
        assert page.evaluate("project") == strict
        run(None)
        page.click("#redo")
        assert page.evaluate("project") == shortest
        run(80)

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        count = by_id(json.loads(data))["count"]
        assert count["op"]["array_trip_count"]["shortest"] is True
        assert count["inputs"] == ["a", "b"]
        load("最短配列-" + language, data)
        page.click('#nodes [data-id="count"]')
        assert page.is_checked("#tripShortest")
        run(80)

        # Exercise a third length constraint and the omitted flag through the
        # same decoder used to open a user project. Only a and b are multiplied.
        count = by_id(original)["count"]
        count["op"] = {"array_trip_count": {}}
        count["inputs"].append("c")
        original["graph"]["nodes"].append({"id": "c", "op": {"constant": [42]}})
        load("配列三本-" + language, json.dumps(original, ensure_ascii=False).encode("utf-8"))
        run(None)
        use_shortest()
        assert page.evaluate("node('count').inputs") == ["a", "b", "c"]
        run(20)
        page.click('#nodes [data-id="c"]')
        page.fill("#constantValue", "[]")
        page.click("#panel .primary")
        run(0)

        # Remove the middle connection. The third array moves up and the
        # spare pin can immediately accept another array.
        page.click('#nodes [data-id="count"]')
        page.click('#panel [data-disconnect="array1"]')
        assert page.evaluate("node('count').inputs") == ["a", "c"]
        run(0)
        page.click('#nodes [data-id="b"] .pin.out')
        page.click('#nodes [data-id="count"] .pin[data-port="array2"]')
        assert page.evaluate("node('count').inputs") == ["a", "c", "b"]
        run(0)

    assert not errors, errors
    browser.close()
    print("OK: ja/en array counts, explicit shortest, mismatch, undo/redo, reload and empty input")
