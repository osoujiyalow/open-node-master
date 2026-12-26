"""Check typed For collections and the original number-array output in offline WASM."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML
maximum = 2**64 - 1
minimum = -(2**63)


def scalar(dtype, value):
    return {"dtype": dtype, "value": str(value)}


def vector(dtype, values):
    return {"dtype": dtype, "values": [str(v) for v in values]}


fixture = {
    "schema_version": 2,
    "graph": {"nodes": [
        {"id": "count", "op": {"constant": 3}},
        {"id": "seed", "op": {"constant": scalar("u64", maximum - 3)}},
        {"id": "loop", "op": {"for_loop": {"body": {"id": "step", "version": 1}}},
         "inputs": ["count", "seed"]},
        {"id": "states", "op": {"collect": {"accept": "all"}}, "inputs": ["loop"]},
        {"id": "pick", "op": {"collect": {"value": "i", "accept": "all"}}, "inputs": ["loop"]},
        {"id": "raw", "op": "display", "inputs": ["states"]},
        {"id": "chosen", "op": "display", "inputs": ["pick"]},
        {"id": "last", "op": "display", "inputs": ["loop"]},
    ]},
    "subgraphs": [{
        "id": "step", "version": 1, "output": "next",
        "exports": ["i", "ratio", "signed", "all", "none"],
        "graph": {"nodes": [
            {"id": "prior", "op": {"param": {"index": 0, "ty": {"scalar": "u64"}}}},
            {"id": "i", "op": {"param": {"index": 1, "ty": "number"}}},
            {"id": "one", "op": {"constant": scalar("u64", 1)}},
            {"id": "next", "op": "add", "inputs": ["prior", "one"]},
            {"id": "ratio", "label": "比率 / Ratio", "op": {"constant": scalar("f32", -1.25)}},
            {"id": "signed", "op": {"constant": scalar("i64", minimum)}},
            {"id": "small", "op": {"constant": scalar("i8", -128)}},
            {"id": "all", "op": {"constant": True}},
            {"id": "none", "op": {"constant": False}},
        ]},
    }],
    "layout": {},
}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(viewport={"width": 1600, "height": 1000}, offline=True)
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def load(name, data):
        page.set_input_files("#file", {"name": name + ".onm", "mimeType": "application/json",
                                       "buffer": data})
        page.wait_for_function("expected => !job && name === expected", arg=name)

    def run(chosen, count=3, extra=None):
        expected = {
            "raw": vector("u64", [maximum - 2, maximum - 1, maximum][:count]),
            "chosen": chosen,
            "last": scalar("u64", maximum - 3 + count),
        }
        if extra:
            expected.update(extra)
        assert page.evaluate("typeOf(current(), 'states')") == {"vector": "u64"}
        ty = "array" if isinstance(chosen, list) else {"vector": chosen["dtype"]}
        assert page.evaluate("typeOf(current(), 'pick')") == ty
        page.click("#check")
        page.wait_for_function("!job")
        assert page.evaluate("result?.valid"), page.inner_text("#report")
        page.click("#run")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == expected, page.inner_text("#report")

    def choose(value, accept="all"):
        page.click('#nodes [data-id="pick"]')
        page.select_option("#collectValue", value=value)
        page.select_option("#collectAccept", value=accept)
        page.click("#panel .primary")

    signed = vector("i64", [minimum] * 3)
    fractions = vector("f32", [-1.25] * 3)
    for language in ("ja", "en"):
        if language == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == language
        load("型付き収集-" + language, json.dumps(fixture, ensure_ascii=False).encode("utf-8"))
        run([0, 1, 2])
        choose("signed")
        run(signed)
        choose("ratio")
        run(fractions)
        page.click("#undo")
        run(signed)
        page.click("#redo")
        run(fractions)
        choose("ratio", "none")
        run(vector("f32", []))
        choose("", "none")
        run(vector("u64", []))
        choose("ratio")

        # A private signed value can become an additional collected output.
        page.click('#nodes [data-id="loop"] .nodeTitle', button="right")
        page.click('#menu [data-action="collect-values"]')
        assert page.input_value("#collectionValue") == "next"
        page.select_option("#collectionValue", value="small")
        page.select_option("#collectionAccept", value="all")
        page.click("#collectionApply")
        page.wait_for_selector("#collectionDialog", state="hidden")
        display, = page.evaluate("[...selected]")
        assert page.evaluate("project.subgraphs[0].exports.at(-1)") == "small"
        extra = {display: vector("i8", [-128] * 3)}
        run(fractions, extra=extra)

        with page.expect_download() as saved:
            page.click("#save")
        data = saved.value.path().read_bytes()
        main = {n["id"]: n for n in json.loads(data)["graph"]["nodes"]}
        assert main["seed"]["op"]["constant"] == scalar("u64", maximum - 3)
        assert main["pick"]["op"] == {"collect": {"value": "ratio", "accept": "all"}}
        load("復元-" + language, data)
        run(fractions, extra=extra)

        page.click('#nodes [data-id="count"]')
        page.fill("#constantValue", "0")
        page.click("#panel .primary")
        run(vector("f32", []), count=0, extra={display: vector("i8", [])})
        page.click("#undo")
        run(fractions, extra=extra)
        choose("i")
        run([0, 1, 2], extra=extra)

    assert not errors, errors
    browser.close()
    print("OK: ja/en u64 precision, signed integers, f32, Number arrays, empty vectors and save")
