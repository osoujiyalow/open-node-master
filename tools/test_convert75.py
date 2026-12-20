"""Exercise Phase 7.5 conversion via CLI. No Python/Rust fixture is executed."""
import ast
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target" / "debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")
EXT = {"python": ".py", "rust": ".rs"}


class Conversion75(unittest.TestCase):
    def invoke(self, folder, *args, reject=False):
        process = subprocess.run(
            [CLI, *args], cwd=folder, encoding="utf-8", capture_output=True, timeout=15
        )
        if reject:
            self.assertGreater(process.returncode, 0, args)
            self.assertRegex(process.stderr, r"\[[A-Z0-9_]+\]", args)
        else:
            self.assertEqual(process.returncode, 0, (args, process.stderr))
        return process.stdout

    def verify_graph(self, path, samples):
        doc = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(doc["schema_version"], 2)
        nodes = {node["id"]: node for node in doc["graph"]["nodes"]}
        for arg, expected in samples.items():
            # Edit a disposable copy. Only run the fixed arithmetic/text ONM graphs.
            test_path = path
            if arg is not None:
                self.assertIn("constant", nodes["arg0"]["op"])
                nodes["arg0"]["op"]["constant"] = arg
                test_path = path.with_suffix(".sample.onm")
                test_path.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf-8")
            actual = json.loads(self.invoke(path.parent, "run", test_path))
            if not isinstance(expected, dict):
                expected = {"result": expected}
            self.assertEqual(actual, expected, (path.name, arg))

    def routes(self, python, rust, samples):
        for source_lang, content in [("python", python), ("rust", rust)]:
            with self.subTest(source=source_lang), tempfile.TemporaryDirectory() as temp:
                folder = Path(temp)
                source = folder / ("変換 元" + EXT[source_lang])
                source.write_text(content, encoding="utf-8")
                graph = folder / "before.onm"
                self.invoke(folder, "import", source_lang, source, graph)
                self.verify_graph(graph, samples)
                for target, ext in EXT.items():
                    with self.subTest(target=target):
                        generated = folder / ("generated" + ext)
                        after = folder / (target + ".onm")
                        self.invoke(folder, "export", target, graph, generated)
                        # Parse the actual generated text with an independent syntax checker.
                        # Neither parser runs the code or expands macros.
                        if target == "python":
                            ast.parse(generated.read_text(encoding="utf-8"))
                        else:
                            syntax = subprocess.run(
                                ["rustfmt", "--edition", "2024", "--emit", "stdout"],
                                input=generated.read_bytes(), cwd=folder,
                                capture_output=True, timeout=20,
                            )
                            self.assertEqual(syntax.returncode, 0, syntax.stderr)
                        self.invoke(folder, "import", target, generated, after)
                        self.verify_graph(after, samples)

    def test_reserved_languages(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            info = json.loads(self.invoke(folder, "languages"))
            ready = {t["id"] for t in info if t["import"] and t["export"]}
            self.assertEqual(ready, {"rust", "python"})
            for target in ["c", "cpp", "csharp"]:
                self.assertTrue(any(t["id"] == target for t in info))
                source = folder / "sample"
                source.write_text("2 + 3", encoding="utf-8")
                dest = folder / "out.onm"
                self.invoke(folder, "import", target, source, dest, reject=True)
                self.assertFalse(dest.exists())

    def test_for(self):
        self.routes(
            "total = 0.0\nfor i in range(5):\n    total += 2.0\nprint(total)\n",
            'fn main() { let mut total: f64 = 0.0; for i in 0..5 { total += 2.0; } println!("{}", total); }',
            {None: 10},
        )

    def test_while(self):
        self.routes(
            "total = 0.0\nwhile total < 10.0:\n    total += 2.0\nprint(total)\n",
            'fn main() { let mut total: f64 = 0.0; while total < 10.0 { total += 2.0; } println!("{}", total); }',
            {None: 10},
        )

    def test_while_initially_false_preserves_seed(self):
        self.routes(
            "total = 12.0\nwhile total < 10.0:\n    total += 2.0\nprint(total)\n",
            'fn main() { let mut total: f64 = 12.0; while total < 10.0 { total += 2.0; } println!("{}", total); }',
            {None: 12},
        )

    def test_case(self):
        self.routes(
            'def calculate(key: str) -> float:\n'
            '    if key == "開始":\n        return 1.0\n'
            '    elif key == "停止":\n        return 2.0\n'
            '    else:\n        return 0.0\n',
            'fn calculate(key: &str) -> f64 { match key { "開始" => 1.0, "停止" => 2.0, _ => 0.0, } }',
            {"開始": 1, "停止": 2, "未定義": 0},
        )

    def test_array_result(self):
        self.routes(
            "def calculate() -> list[float]:\n    return [1.0, 2.0]\n",
            "fn calculate() -> [f64; 2] { [1.0, 2.0] }",
            {None: [1, 2]},
        )

    def test_array_sum(self):
        self.routes(
            "def measure() -> float:\n    return sum([1.0, 2.5, 3.0])\n",
            "fn measure() -> f64 { [1.0, 2.5, 3.0].iter().sum::<f64>() }",
            {None: 6.5},
        )

    def test_scalar_count(self):
        self.routes(
            'def chars() -> int:\n    return len("測定😀")\n',
            'fn chars() -> usize { "測定😀".chars().count() }',
            {None: 3},
        )

    def test_utf8_byte_count(self):
        self.routes(
            'def length() -> int:\n    return len("測定😀".encode("utf-8"))\n',
            'fn length() -> usize { "測定😀".len() }',
            {None: 10},
        )

    def test_concat(self):
        self.routes(
            'def join() -> str:\n    return "測" + "定"\n',
            'fn join() -> String { String::from("測") + "定" }',
            {None: "測定"},
        )

    def test_call_and_tuple_unpacking(self):
        self.routes(
            "def scale(x: float) -> tuple[float, float]:\n    return x * 2.0, x + 1.0\n\n"
            "def measure(x: float) -> float:\n    a, b = scale(x)\n    return a - b\n",
            "fn scale(x: f64) -> (f64, f64) { (x * 2.0, x + 1.0) }\n"
            "fn measure(x: f64) -> f64 { let (a,b) = scale(x); a - b }",
            {0: -1, 20: 19},
        )

    def test_multiple_displays(self):
        self.routes(
            "def scale(x: float) -> tuple[float, float]:\n    return x * 2.0, x + 1.0\n",
            "fn scale(x: f64) -> (f64, f64) { (x * 2.0, x + 1.0) }",
            {20: {"result": 40, "result1": 21}},
        )

    def test_rejects_external_actions_without_partial_output(self):
        sources = {
            "python": 'open("unexpected", "w").close()\nprint(1.0)\n',
            "rust": 'fn main() { std::fs::write("unexpected", "x").unwrap(); }',
        }
        for lang, text in sources.items():
            with self.subTest(lang=lang), tempfile.TemporaryDirectory() as temp:
                folder = Path(temp)
                source = folder / ("拒否" + EXT[lang])
                source.write_text(text, encoding="utf-8")
                graph = folder / "rejected.onm"
                self.invoke(folder, "import", lang, source, graph, reject=True)
                self.assertFalse(graph.exists())
                self.assertFalse((folder / "unexpected").exists())


if __name__ == "__main__":
    unittest.main()
