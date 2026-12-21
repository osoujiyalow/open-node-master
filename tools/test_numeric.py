"""Black-box regression checks for Phase 10.7 numeric files."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")


class NumericFiles(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.work = Path(tmp.name)

    def cli(self, *args, error=None):
        p = subprocess.run([CLI, *args], cwd=self.work, capture_output=True,
                           encoding="utf8", timeout=30)
        if error:
            self.assertNotEqual(p.returncode, 0)
            self.assertIn(error, p.stderr)
        else:
            self.assertEqual(p.returncode, 0, p.stderr)
        return p.stdout

    def test_exact_counter(self):
        path = ROOT / "examples/bridge/counter.csv"
        self.cli("bridge", "convert", "csv", path, "tsv", "c.tsv")
        self.cli("bridge", "convert", "tsv", "c.tsv", "onm", "c.onm")
        result = json.loads(self.cli("run", "c.onm"))
        self.assertEqual(result["show_value0"], {
            "dtype": "u64", "values": ["9007199254740993", "18446744073709551615"]})
        self.cli("bridge", "convert", "onm", "c.onm", "csv", "c.csv")
        self.assertEqual((self.work / "c.csv").read_text(encoding="utf8"),
                         path.read_text(encoding="utf8"))

    def test_old_narrow_array_and_range(self):
        path = ROOT / "examples/bridge/typed.csv"
        self.cli("bridge", "convert", "csv", path, "onm", "c.onm")
        out = self.work / "c.onm"
        doc = json.loads(out.read_bytes())
        node = next(n for n in doc["graph"]["nodes"] if n["id"] == "value0")
        node["op"]["constant"] = [1.0, 2.0]
        out.write_text(json.dumps(doc), encoding="utf8")
        self.cli("bridge", "convert", "onm", out, "csv", "legacy.csv")
        self.assertEqual((self.work / "legacy.csv").read_text(encoding="utf8"),
                         path.read_text(encoding="utf8"))
        node["op"]["constant"] = [1.0, 32768.0]
        out.write_text(json.dumps(doc), encoding="utf8")
        self.cli("bridge", "convert", "onm", out, "csv", "bad.csv", error="BRIDGE")
        self.assertFalse((self.work / "bad.csv").exists())

    def test_version_and_invalid_encodings(self):
        doc = json.loads((ROOT / "examples/numeric.onm").read_bytes())
        path = self.work / "test.onm"
        doc["schema_version"] = 1
        path.write_text(json.dumps(doc), encoding="utf8")
        self.cli("check", path, error="VERSION")
        doc["schema_version"] = 2
        for bad in [["i8", "1"], {"dtype": "u64", "value": 9007199254740993},
                    {"dtype": "i8", "value": "1", "values": ["1"]}]:
            doc["graph"]["nodes"][0]["op"]["constant"] = bad
            path.write_text(json.dumps(doc), encoding="utf8")
            self.cli("check", path, error="JSON")


if __name__ == "__main__":
    unittest.main()
