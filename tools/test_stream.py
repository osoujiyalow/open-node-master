"""Native mock DAQ with a bounded recorder and an independent display."""
import csv
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")
DEMO = ROOT / "examples/daq/synchronized.onm"


class Stream(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.work = Path(temp.name)

    def command(self, *args, error=None):
        p = subprocess.run([CLI, "--lang", "ja", *args], cwd=self.work,
                           capture_output=True, encoding="utf8", timeout=30)
        if error:
            self.assertEqual(p.returncode, 2, p)
            self.assertIn(error, p.stderr)
            self.assertEqual(p.stdout, "")
            return
        self.assertEqual(p.returncode, 0, p.stderr)
        return json.loads(p.stdout)

    def test_detached_preview_preserves_every_sample(self):
        old = self.command("daq", "record", DEMO, "reference.csv")
        expected = (self.work / "reference.csv").read_bytes()
        with (self.work / "reference.csv").open(encoding="utf8") as src:
            self.assertEqual(len(list(csv.DictReader(src))), 600)
        for name, options in [("live.csv", []), ("muted.csv", ["no-display"])]:
            result = self.command("daq", "stream", DEMO, name, "1", "5000", *options)
            self.assertEqual(result["outputs"], old)
            self.assertEqual(result["bytes"], len(expected))
            self.assertEqual((self.work / name).read_bytes(), expected)
            if options:
                self.assertIsNone(result["latest"])
            else:
                self.assertGreater(result["latest"]["version"], 0)
                self.assertEqual(result["latest"]["time_ms"], 2000)

    def test_failed_acquisition_and_bad_options_do_not_publish(self):
        bad = json.loads(DEMO.read_bytes())
        bad["graph"]["nodes"][2]["op"]["acquire"]["plan"]["deadline_ms"] = 51
        (self.work / "timeout.onm").write_text(json.dumps(bad), encoding="utf8")
        self.command("daq", "stream", "timeout.onm", "bad.csv", "2", "5000", error="TIMEOUT")
        for c, t in [("0", "0"), ("65537", "0"), ("1", "60001"), ("1", "-1")]:
            self.command("daq", "stream", DEMO, "bad.csv", c, t, error="SYNC_CONFIG")
        self.assertFalse((self.work / "bad.csv").exists())

    def test_never_overwrite(self):
        path = self.work / "taken.csv"
        path.write_bytes(b"first")
        self.command("daq", "stream", DEMO, path, "8", "5000", error="EXISTS")
        self.assertEqual(path.read_bytes(), b"first")


if __name__ == "__main__":
    unittest.main()
