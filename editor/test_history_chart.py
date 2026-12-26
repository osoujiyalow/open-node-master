"""UI-014. Bound each task/channel chart while retaining every CSV sample."""
import csv
import shutil

from playwright.sync_api import sync_playwright

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

html = DEFAULT_HTML

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page(offline=True, viewport={"width": 1440, "height": 960})
    page.set_default_timeout(20000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("dialog", lambda d: d.accept())
    page.set_content(html.read_text(encoding="utf-8"), timeout=60000)

    # Arrival order is independent of timestamp order. Growing does not recover evicted samples.
    result = page.evaluate("""() => {
        let rejected = false;
        try { new SampleHistory(0); } catch { rejected = true; }
        const s = new SampleHistory(3);
        const points = [[9,1], [3,2], [7,3], [7,4]];
        for (const point of points) s.push(point);
        const full = s.snapshot();
        const last = s.at(-1);
        let badResize = false;
        try { s.resize(0); } catch { badResize = true; }
        const intact = s.snapshot();
        s.resize(2);
        s.resize(5);
        const grown = s.snapshot();
        for (let i=5; i<=20; ++i) s.push([i*2, i]);
        return {rejected, badResize, full, last, intact, grown, final:s.snapshot(), length:s.length};
    }""")
    assert result["rejected"] and result["badResize"]
    assert result["full"] == result["intact"] == [[3, 2], [7, 3], [7, 4]]
    assert result["last"] == [7, 4] and result["grown"] == [[7, 3], [7, 4]]
    assert result["length"] == 5 and result["final"] == [[i * 2, i] for i in range(16, 21)]

    assert page.evaluate("""() => {
        const s = new SampleHistory(4294967295);
        const sample = [5, 6];
        s.push(sample);
        sample[1] = 9;
        s.at(-1)[1] = 10;
        s.snapshot()[0][0] = 20;
        for (const invalid of [4294967296, 1.5, -1]) {
            try { s.resize(invalid); return false; } catch {}
        }
        return s.at(0)[0] === 5 && s.at(-1)[1] === 6 && s.length === 1;
    }""")

    capacity = page.locator("#liveCapacity")
    error = page.locator("#liveCapacityError")

    def resize(size):
        capacity.fill(str(size))
        capacity.blur()

    def series():
        return page.evaluate("Object.fromEntries([...liveSeries].map(([k,s]) => [k,s.points.snapshot()]))")

    def snapshot():
        return page.evaluate("str([project, undo, redo, dirty])")

    def download():
        with page.expect_download() as saved:
            page.click("#liveSave")
        with saved.value.path().open(encoding="utf-8-sig", newline="") as stream:
            return list(csv.DictReader(stream))

    messages = set()
    page.select_option("#example", label="synchronized")
    for lang in ("ja", "en"):
        if lang == "en":
            page.click("#lang")
        assert page.locator("html").get_attribute("lang") == lang
        original = snapshot()
        page.evaluate("startMonitor()")
        resize(3)
        page.evaluate("""() => {
            const frame = (task, offset, values, times_ms) => monitorFrame({
                channels:["ai0"], rows:values.map(v => [v]), times_ms,
                task, name:"test", unit:"V", offset, ms:times_ms.at(-1)
            });
            frame(0, 0, [1,2], [10,20]);
            frame(1, 0, [11,12], [15,25]);
            frame(0, 2, [3,4], [30,40]);
        }""")
        assert series() == {"0:ai0": [[20, 2], [30, 3], [40, 4]], "1:ai0": [[15, 11], [25, 12]]}
        retained = series()
        assert page.evaluate("[-1e308,0,1e308].map(v=>monitorRatio(v,-1e308,1e308))") == [0,0.5,1]
        resize("3.0000000000000001")
        assert error.is_visible() and series() == retained
        resize(0)
        assert error.is_visible() and error.inner_text().strip()
        messages.add(error.inner_text())
        assert series() == retained
        resize(1)
        assert not error.text_content().strip()
        resize(7)
        assert series() == {"0:ai0": [[40, 4]], "1:ai0": [[25, 12]]}
        page.evaluate("finishMonitor(true)")
        saved = download()
        assert [int(r["value"]) for r in saved] == [1, 2, 11, 12, 3, 4]
        assert snapshot() == original
        page.click("#liveClose")

        # Run the offline mock acquisition through the actual worker.
        page.click("#run")
        page.wait_for_function("!job || liveCSV.length > 1")
        assert page.evaluate("!!job"), page.inner_text("#report")
        resize(3)
        page.wait_for_function("!job")
        assert page.get_attribute("#liveDAQ", "data-state") == "complete", page.inner_text("#report")
        assert page.evaluate("result.outputs.samples") == 400
        saved = download()
        assert len(saved) == 600
        all_points = {}
        for row in saved:
            key = row["task"] + ":" + row["channel"]
            all_points.setdefault(key, []).append([float(row["time_ms"]), float(row["value"])])
        assert set(all_points) == {"0:ai0", "1:di0"}
        assert series() == {key: points[-3:] for key, points in all_points.items()}
        assert snapshot() == original
        page.click("#liveClose")

    assert len(messages) == 2, messages
    assert not errors, errors
    browser.close()
    print("OK: ja/en history capacity, order, resize, task isolation, mock run and full CSV")
