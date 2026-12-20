"""CLI conversion tests. Never evaluate, compile, or import Python/Rust source."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target" / "debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")
EXT = {"python": ".py", "rust": ".rs"}
SOURCES = {
    "python": "def calculate(x: float) -> float:\n    return x * 2.0 + 2.0\n",
    "rust": "fn calculate(x: f64) -> f64 { x * 2.0 + 2.0 }\n",
}


class ConversionTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="onm-convert-")
        self.addCleanup(directory.cleanup)
        self.work = Path(directory.name)

    def cli(self, *args, fail=False):
        result = subprocess.run(
            [CLI, *args], cwd=self.work, capture_output=True,
            encoding="utf-8", timeout=15, check=False,
        )
        if fail:
            self.assertGreater(result.returncode, 0, args)
            self.assertRegex(result.stderr, r"\[[A-Z0-9_]+\]", args)
        else:
            self.assertEqual(result.returncode, 0, (args, result.stderr))
        return result

    def convert(self, command, lang, source, dest, fail=False):
        original = source.read_bytes()
        result = self.cli(command, lang, source, dest, fail=fail)
        self.assertEqual(source.read_bytes(), original, source)
        if not fail:
            self.assertTrue(dest.is_file(), dest)
        return result

    def arithmetic(self, graph):
        # Only run ONM graphs derived from the fixed pure arithmetic fixtures.
        self.cli("check", graph)
        doc = json.loads(graph.read_text(encoding="utf-8"))
        nodes = {node["id"]: node for node in doc["graph"]["nodes"]}
        self.assertEqual(nodes["arg0"]["op"], {"constant": 0})
        self.assertEqual(nodes["result"]["op"], "display")
        self.assertEqual(json.loads(self.cli("run", graph).stdout), {"result": 2})
        nodes["arg0"]["op"]["constant"] = 20
        sample = graph.with_suffix(".sample.onm")
        sample.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf-8")
        self.assertEqual(json.loads(self.cli("run", sample).stdout), {"result": 42})

    def test_round_trips_and_cross_language_exports(self):
        for src_lang, text in SOURCES.items():
            source = self.work / ("計算 " + src_lang + EXT[src_lang])
            source.write_text(text, encoding="utf-8")
            graph = source.with_suffix(".onm")
            self.convert("import", src_lang, source, graph)
            self.arithmetic(graph)
            for dst_lang in EXT:
                with self.subTest(source=src_lang, target=dst_lang):
                    dest = self.work / (src_lang + "-to-" + dst_lang + EXT[dst_lang])
                    self.convert("export", dst_lang, graph, dest)
                    emitted = dest.read_text(encoding="utf-8")
                    signature = (r"def calculate\(\w+:\s*float\)\s*->\s*float\s*:"
                                 if dst_lang == "python"
                                 else r"fn calculate\(\w+:\s*f64\)\s*->\s*f64\s*\{")
                    self.assertRegex(emitted, signature)
                    again = dest.with_suffix(".onm")
                    self.convert("import", dst_lang, dest, again)
                    self.arithmetic(again)

    def test_source_encoding_and_limits(self):
        for lang, text in SOURCES.items():
            source = self.work / ("入力" + EXT[lang])
            graph = self.work / (lang + ".onm")
            with self.subTest(language=lang):
                for data, code in [(b"\xff", "UTF8"), (b" " * 65537, "LIMIT")]:
                    source.write_bytes(data)
                    error = self.convert("import", lang, source, graph, fail=True)
                    self.assertIn(f"[{code}]", error.stderr)
                    self.assertFalse(graph.exists())
                source.write_bytes(text.replace("\n", "\r\n").encode("utf-8-sig"))
                self.convert("import", lang, source, graph)
                self.arithmetic(graph)

    def test_import_and_export_refuse_existing_files(self):
        for lang, text in SOURCES.items():
            with self.subTest(language=lang):
                source = self.work / (lang + EXT[lang])
                source.write_text(text, encoding="utf-8")
                graph = source.with_suffix(".onm")
                self.convert("import", lang, source, graph)
                # Distinct sentinel bytes catch even a deterministic rewrite.
                graph.write_bytes(graph.read_bytes() + b"\n  ")
                saved = graph.read_bytes()
                self.convert("import", lang, source, graph, fail=True)
                self.assertEqual(graph.read_bytes(), saved)
                self.convert("export", lang, graph, source, fail=True)
                self.assertEqual(source.read_text(encoding="utf-8"), text)

    def test_unsupported_input_has_no_side_effects_or_partial_output(self):
        marker = self.work / "unexpected.txt"
        unsupported = {
            "python": 'open("unexpected.txt", "w").close()\n' + SOURCES["python"],
            "rust": 'fn main() { std::fs::write("unexpected.txt", "x").unwrap(); }\n',
        }
        for lang, text in unsupported.items():
            with self.subTest(language=lang):
                source = self.work / ("拒否" + EXT[lang])
                source.write_text(text, encoding="utf-8")
                dest = self.work / (lang + ".onm")
                failure = self.convert("import", lang, source, dest, fail=True)
                self.assertRegex(failure.stderr, r"\[(UNSUPPORTED|SYNTAX|SOURCE_TYPE)\]")
                self.assertFalse(dest.exists())
                self.assertFalse(marker.exists())
                # This graph contains text, Case and several displays.
                out = self.work / ("unsupported" + EXT[lang])
                failure = self.convert("export", lang, ROOT / "examples/bilingual.onm", out, fail=True)
                self.assertIn("[UNSUPPORTED]", failure.stderr)
                self.assertFalse(out.exists())


if __name__ == "__main__":
    unittest.main()
