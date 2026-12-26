"""UI-001 and UI-019. Commit typed values and apply closed ranges atomically."""
import re
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def typed(dtype, value):
    return {"dtype": dtype, "value": str(value)}


top = 2**64 - 1
nodes = []
for key, value in [("plain", 3), ("signed", typed("i8", 1)), ("wide", typed("u64", top - 2))]:
    nodes.extend([{"id": key, "op": {"constant": value}},
                  {"id": key + "_out", "op": "display", "inputs": [key]}])
project = {"schema_version": 2, "subgraphs": [], "layout": {}, "graph": {"nodes": nodes}}

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def check(*args):
        return page.evaluate("args => checkRange(...args)", list(args))

    # Direct decimal -> f32, including ties on both sides, tiny subnormals
    # and the last finite number. A double rounding would lose the final digit.
    midpoint = "1.000000059604644775390625"
    above = typed("f32", midpoint + "00001")
    one = typed("f32", 1)
    assert check(above, typed("f32", 0), one, "clamp")["correction"]["original"] == above
    assert not check(typed("f32", midpoint), one, one)["correction"]
    assert page.evaluate("decimalF32('-100000005960464477539062500001e-29')") == -(1+2**-23)
    assert page.evaluate("decimalF32('1.00000017881393432617187499999')") == 1+2**-23
    tiny = str(5**150 + 1) + "e-150"
    assert page.evaluate("text => decimalF32(text)", tiny) == 2**-149
    last = str(2**128 - 2**103 - 1)
    assert page.evaluate("text => decimalF32(text)", last) == float(2**128 - 2**104)

    for value in (2, 3, 4):
        assert check(value, 2, 4) == {"value": value, "correction": None}
        assert check(value, 2, 4, "clamp") == {"value": value, "correction": None}
    assert check(2, 2, 2) == {"value": 2, "correction": None}
    assert check(-20, 0, 10, "clamp") == {"value": 0, "correction": {"original": -20, "corrected": 0}}
    assert check(8, 2, 2, "clamp") == {"value": 2, "correction": {"original": 8, "corrected": 2}}
    low, high, big = (typed("u64", n) for n in (top - 2, top - 1, top))
    assert check(big, low, high, "clamp") == {
        "value": high, "correction": {"original": big, "corrected": high}}
    for args in [[5, 2, 4], [-20, 0, 10], [1, 2, 2], [3, 4, 2, "clamp"],
                 [big, low, high], [typed("i8", 1), typed("i8", 0), typed("u8", 3), "clamp"]]:
        assert page.evaluate("""args => {
            try { checkRange(...args); return false; }
            catch (error) { return !!error.message; }
        }""", args), args
    assert page.evaluate("""() => [[NaN,0,1], [0,NaN,1], [0,0,NaN]].every(args => {
        try { checkRange(...args, "clamp"); return false; }
        catch (error) { return !!error.message; }
    })""")

    def row(key):
        return page.locator(f'.dash-field[data-input="{key}"]')

    def field(key):
        return row(key).locator('[id^="dashInput"]')

    def configure(key, low, high, policy=None):
        details = row(key).locator("details.rangeSettings")
        if not details.evaluate("el => el.open"):
            details.locator("summary").click()
        details.locator(".rangeMin").fill(str(low))
        details.locator(".rangeMax").fill(str(high))
        selector = details.locator(".rangePolicy")
        if policy is None:
            assert selector.input_value() == "reject"
        else:
            selector.select_option(policy)

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def rejected():
        before = snapshot()
        page.click("#dashApply")
        assert page.inner_text("#dashError").strip()
        assert snapshot() == before
        return page.inner_text("#dashError")

    def commit():
        page.click("#dashApply")
        assert not page.inner_text("#dashError").strip()
        notice = page.locator("#dashCorrection")
        return notice.inner_text().strip() if notice.is_visible() else ""

    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.evaluate("doc => load(doc, '入力範囲 / Input range')", project)
        page.click("#front")
        before = snapshot()
        field("signed").fill("-")
        assert snapshot() == before
        field("signed").fill("-5")
        assert not commit()
        assert page.evaluate("node('signed').op.constant") == typed("i8", -5)
        field("signed").fill("128")
        rejected()
        assert page.evaluate("node('signed').op.constant") == typed("i8", -5)
        field("signed").fill("-5")
        configure("plain", 0, 10)
        field("plain").fill("-20")
        messages.add(rejected())
        assert page.evaluate("node('plain').op.constant") == 3
        configure("plain", 10, 0, "clamp")
        rejected()
        configure("plain", 0, 10, "clamp")
        # A later type error must not commit an earlier clamped input.
        field("signed").fill("128")
        rejected()
        assert page.evaluate("node('plain').op.constant") == 3
        field("signed").fill("-5")
        notice = commit()
        assert re.search(r"-20\D+0(?!\d)", notice), notice
        assert page.evaluate("node('plain').op.constant") == 0
        assert not commit()
        configure("plain", "", "", "reject")
        field("plain").fill("12")
        configure("signed", -4, 4, "clamp")
        configure("wide", top - 2, top - 1, "clamp")
        field("wide").fill(str(top))
        notice = commit()
        assert all(str(v) in notice for v in [-5, -4, top, top - 1]), notice
        assert page.evaluate("undo.length") == 3
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs") == {
            "plain_out": 12, "signed_out": typed("i8", -4), "wide_out": high}
        page.click("#diagram")
        page.click("#undo")
        assert page.evaluate("node('plain').op.constant") == 0
        assert page.evaluate("node('signed').op.constant") == typed("i8", -5)
        assert page.evaluate("node('wide').op.constant") == low

    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en range policy, i8 commit, u64 precision, correction notices, atomic apply and undo")
