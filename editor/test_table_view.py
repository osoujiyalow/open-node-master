"""UI-010. Read-only, column-formatted views of rank-two output tensors."""
import json
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML


def tensor(rows, cols, dtype, values):
    return {"shape": [str(rows), str(cols)], "data": {"dtype": dtype, "values": values}}


square = tensor(2, 2, "u8", list("1234"))
floating = tensor(1, 2, "f64", ["1.234", "1.234"])
empty = tensor(0, 2, "f64", [])
booleans = {"shape": ["1", "2"], "values": [True, False]}
exact = tensor(1, 2, "u64", ["9007199254740993", "18446744073709551615"])
labels = ["温度😀", "voltage"]

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(15000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    def inspect(data, formats=None):
        result = page.evaluate("""args => {
            const view = dashboardTable(...args);
            const headers = Array.from({length:view.cols}, (_,c) => view.header(c));
            const cells = Array.from({length:view.rows}, (_,r) =>
                Array.from({length:view.cols}, (_,c) => view.cell(r,c)));
            return {headers, cells, args};
        }""", [data, labels, formats])
        assert result["args"] == [data, labels, formats]
        assert result["headers"] == labels
        return result["cells"]

    assert inspect(square) == [["1", "2"], ["3", "4"]]
    assert inspect(empty) == []
    assert inspect(floating, [1, 3]) == [["1.2", "1.234"]]
    assert inspect(exact, [None, 1]) == [["9007199254740993", "18446744073709551615.0"]]
    assert inspect(exact) == [exact["data"]["values"]]
    yes, no = inspect(booleans)[0]
    assert yes and no and yes != no
    for args in [[square, ["A"], None], [square, labels, [2]], [square, labels, [16, None]],
                 [booleans, labels, [None, 0]], [empty, labels, [1, 2, 3]]]:
        assert page.evaluate("""args => {
            const before = JSON.stringify(args);
            try { dashboardTable(...args); return false; }
            catch (error) { return !!error.message && JSON.stringify(args) === before; }
        }""", args), args

    card = page.locator('.dash-card[data-output="reshaped"]')
    dialog = page.locator("#tableDialog")
    grid = dialog.locator("#tableGrid")
    error = dialog.locator("#tableError")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty, result])")

    def configure(names, formats):
        page.fill("#tableNames", json.dumps(names, ensure_ascii=False))
        page.fill("#tableFormats", json.dumps(formats))
        page.click("#tableApply")
        assert snapshot() == before

    def contents():
        return (grid.locator("thead th").all_text_contents(),
                grid.locator("tbody td").all_text_contents())

    unsafe_label = '<img src=x onerror="window.injected=1">温度'
    names = [unsafe_label, "電圧😀"]
    messages = set()
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        page.select_option("#example", label="matrix")
        page.click("#front")
        page.click("#dashRun")
        page.wait_for_function("!job")
        assert page.evaluate("result?.outputs?.reshaped") == tensor(3, 2, "u8", list("123456"))
        assert not page.locator('.dash-card[data-output="count"] .tableOpen').count()
        before = snapshot()
        card.locator(".tableOpen").click()
        dialog.wait_for()
        assert grid.locator("tbody tr").count() == 3
        assert contents()[1] == list("123456")
        configure(names, [1, 3])
        assert not error.text_content().strip()
        assert contents() == (names, ["1.0", "2.000", "3.0", "4.000", "5.0", "6.000"])
        assert not grid.locator("img").count() and not page.evaluate("!!window.injected")
        valid = contents()
        for bad_names, bad_formats in [(["missing"], [1, 3]), (labels, [1]), (labels, [0, 16])]:
            configure(bad_names, bad_formats)
            assert error.is_visible() and error.inner_text().strip()
            assert contents() == valid
        messages.add(error.inner_text())
        configure(labels, [None, 2])
        assert not error.text_content().strip()
        assert contents() == (labels, ["1", "2.00", "3", "4.00", "5", "6.00"])
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        assert snapshot() == before
        page.click("#diagram")

    # Page both dimensions without creating all cells up front.
    page.evaluate("""() => {
        const card = el(document.body, 'div');
        el(card, 'div', '', 'dash-name');
        addTableButton(card, {}, {shape:['51','13'],data:{dtype:'u16',
          values:Array.from({length:663},(_,i) => String(i))}}, 'Paged');
        card.querySelector('.tableOpen').click();
    }""")
    assert grid.locator("tbody td").count() == 600
    dialog.get_by_role("button",name="Next rows").press("Enter")
    assert page.evaluate("document.activeElement.textContent") == "Previous rows"
    dialog.get_by_role("button",name="Next columns").press("Enter")
    assert page.evaluate("document.activeElement.textContent") == "Previous columns"
    assert contents() == (["C13"],["662"])
    page.keyboard.press("Escape")
    dialog.wait_for(state="hidden")
    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en table, row order, headers, per-column digits, u64, Boolean, invalid drafts and no edits")
