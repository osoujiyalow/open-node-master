"""Check observed timing relationships without assuming OS scheduling precision."""
import csv
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")
LANE = dict(id="測定", mode="boundary", period_us=1000, offset_us=100, work_us=[0, 2500, 0])


class Timing(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.work = Path(temp.name)
        self.source = self.work / "周期.json"
        self.dest = self.work / "実測.csv"

    def command(self, action, *args, error=None):
        result = subprocess.run([CLI, "--lang", "ja", "timing", action, *args],
                                cwd=self.work, capture_output=True, encoding="utf8", timeout=20)
        if error:
            self.assertEqual(result.returncode, 2, result)
            self.assertIn(error, result.stderr)
            self.assertEqual(result.stdout, "")
            return
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def write(self, value):
        self.source.write_text(json.dumps(value, ensure_ascii=False), encoding="utf8")

    def test_adjacent_intervals_and_full_width(self):
        maximum = (1 << 64) - 1
        for starts, period, intervals, jitter, peak in [
            ([0, 10, 9, 20], 10, [10, None, 11], [0, None, 1], 1),
            ([0], 1, [], [], None),
            ([], 1, [], [], None),
            ([3, 1], 1, [None], [None], None),
            ([0, 0], maximum, [0], [-maximum], maximum),
            ([0, maximum], 1, [maximum], [maximum - 1], maximum - 1),
        ]:
            with self.subTest(starts=starts):
                self.write(starts)
                self.assertEqual(self.command("analyze", str(period), self.source), dict(
                    intervals_ns=intervals, jitter_ns=jitter, max_abs_jitter_ns=peak))

    def test_real_parallel_traces(self):
        lanes = [LANE, dict(LANE, id="Save", mode="relative", period_us=750),
                 dict(LANE, id="表示", work_us=[0])]
        self.write(lanes)
        result = self.command("run", self.source, self.dest)
        self.assertEqual(result["bytes"], self.dest.stat().st_size)
        self.assertEqual([s["id"] for s in result["lanes"]], [lane["id"] for lane in lanes])
        with self.dest.open(encoding="utf8", newline="") as src:
            rows = list(csv.DictReader(src))
        self.assertEqual(len(rows), sum(len(lane["work_us"]) for lane in lanes))
        for lane, summary in zip(lanes, result["lanes"]):
            period = lane["period_us"] * 1000
            relative = lane["mode"] == "relative"
            records = [r for r in rows if r["id"] == lane["id"]]
            self.assertEqual(len(records), len(lane["work_us"]))
            starts = [int(r["start_ns"]) for r in records]
            self.write(starts)
            stats = self.command("analyze", str(period), self.source)
            minimum = lane["offset_us"] * 1000
            overruns = skipped = 0
            for i, row in enumerate(records):
                start, finish = starts[i], int(row["finish_ns"])
                self.assertGreaterEqual(start, minimum)
                self.assertGreaterEqual(finish, start)
                deadline = start + period if relative else (1 + start // period) * period
                overrun = max(0, finish - deadline)
                missed = 0 if relative else (overrun + period - 1) // period
                self.assertEqual(int(row["iteration"]), i)
                self.assertEqual(int(row["deadline_ns"]), deadline)
                self.assertEqual(int(row["overrun_ns"]), overrun)
                self.assertEqual(int(row["skipped"]), missed)
                self.assertEqual(row["interval_ns"], str(stats["intervals_ns"][i - 1]) if i else "")
                self.assertEqual(row["jitter_ns"], str(stats["jitter_ns"][i - 1]) if i else "")
                minimum = finish + period if relative else deadline + missed * period
                overruns += int(overrun > 0)
                skipped += missed
            self.assertEqual(summary, dict(
                id=lane["id"], samples=len(starts), period_ns=period,
                max_abs_jitter_ns=stats["max_abs_jitter_ns"], overruns=overruns, skipped=skipped))

    def test_refuse_bad_inputs_before_running(self):
        for invalid in [[], [LANE, LANE], [dict(LANE, id=str(i)) for i in range(17)],
                        [dict(LANE, id=" ")], [dict(LANE, id="=cmd")], [dict(LANE, id="x,y")],
                        [dict(LANE, id="x\n")], [dict(LANE, work_us=[])], [dict(LANE, other=1)],
                        [dict(LANE, mode="unknown")], [dict(LANE, offset_us=-1)],
                        [dict(LANE, period_us=0)], [dict(LANE, work_us=[0] * 10001)]]:
            self.write(invalid)
            self.command("run", self.source, self.dest, error="TIME_CONFIG")
        self.write([dict(LANE, work_us=[60_000_000])])
        self.command("run", self.source, self.dest, error="LIMIT")
        self.assertFalse(self.dest.exists())
        self.write([0, 1])
        self.command("analyze", "0", self.source, error="TIME_CONFIG")
        for invalid in [[1 << 64], [-1], [1.5], [False]]:
            self.write(invalid)
            self.command("analyze", "1", self.source, error="TIME_CONFIG")

    def test_existing_output_is_preserved(self):
        self.write([LANE])
        self.dest.write_bytes(b"original")
        self.command("run", self.source, self.dest, error="EXISTS")
        self.assertEqual(self.dest.read_bytes(), b"original")


if __name__ == "__main__":
    unittest.main()
