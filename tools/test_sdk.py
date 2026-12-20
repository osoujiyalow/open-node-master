"""Integration tests for the scoped Python adapter and the local Rust CLI."""
import json
import os
from pathlib import Path
import tempfile
import unittest

from unittest.mock import patch
import subprocess
from onm_sdk import Sdk, SdkError, call_python

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target" / "debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")


class SdkTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="onm-sdk-")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "試験 領域"
        self.root.mkdir()
        self.sdk = Sdk(CLI, self.root)

    def test_requires_explicit_cli_and_language(self):
        with self.assertRaises(ValueError):
            Sdk("onm-cli", self.root)
        with self.assertRaises(ValueError):
            Sdk(CLI, self.root, lang="unknown")

    def make_gain(self):
        package = "倍率.onmp"
        (self.root / package).write_bytes((ROOT / "examples/plugins/gain.onmp").read_bytes())
        return package

    def test_native_cli_denies_implicit_permission(self):
        for command in (["run", "missing.onmp", "[4]"],
                        ["insert", "missing.onmp", "base.onm", "[4]", "out.onm"]):
            result = subprocess.run([CLI, "--lang", "en", "plugin", *command],
                                    capture_output=True, cwd=self.root)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b"DENIED", result.stderr)
            self.assertFalse(result.stdout)

    def test_worker_checks_before_spawn(self):
        with patch("onm_sdk.subprocess.run") as run:
            with self.assertRaises(PermissionError):
                call_python("double_i32", [4])
            for name, args in [("other", [4]), ("double_i32", [True]),
                               ("hypot", [1]), ("sqrt", [float("inf")])]:
                with self.assertRaises((ValueError, TypeError)):
                    call_python(name, args, allow_python=True)
            run.assert_not_called()

    def test_worker_functions_and_errors(self):
        self.assertEqual(call_python("double_i32", [4], allow_python=True), 8)
        self.assertEqual(call_python("hypot", [3, 4], allow_python=True), 5)
        for name, args in [("sqrt", [-1]), ("double_i32", [2**30])]:
            with self.assertRaises(SdkError):
                call_python(name, args, allow_python=True)
        with self.assertRaisesRegex(SdkError, "timed out"):
            call_python("sqrt", [4], allow_python=True, timeout=1e-8)

    def test_japanese_case_package(self):
        package = "日本語の操作.onmp"
        (self.root / package).write_bytes((ROOT / "examples/plugins/command.onmp").read_bytes())
        for text, expected in [("開始", 1), ("停止", 2), ("あ", 0)]:
            with self.subTest(text=text):
                self.assertEqual(self.sdk.run(package, [text], allow_run=True), {"result": expected})

    def test_both_converters_and_create_new(self):
        sources = {
            "python": "def gain(x: float) -> float:\n    return x * 2.0 + 2.0\n",
            "rust": "fn gain(x: f64) -> f64 { x * 2.0 + 2.0 }",
        }
        meta = dict(id="lab.gain", version=1, ja="倍率補正", en="Gain")
        for lang, text in sources.items():
            with self.subTest(lang=lang):
                source = "計算.py" if lang == "python" else "計算.rs"
                (self.root / source).write_text(text, encoding="utf-8")
                package = lang + ".onmp"
                summary = self.sdk.build(lang, source, package, **meta)
                info = self.sdk.inspect(package)
                self.assertEqual(summary, info)
                for key, value in meta.items():
                    self.assertEqual(info[key], value)
                self.assertEqual(info["permissions"], ["pure"])
                self.assertEqual(info["sdk"], 1)
                self.assertEqual(info["signature"], {"inputs": ["number"], "outputs": ["number"]})
                self.assertEqual(self.sdk.run(package, [20], allow_run=True), {"result": 42})
                saved = (self.root / package).read_bytes()
                with self.assertRaises(SdkError):
                    self.sdk.build(lang, source, package, **dict(meta, version=2))
                self.assertEqual((self.root / package).read_bytes(), saved)

    def test_no_implicit_execution_or_sticky_grant(self):
        package = self.make_gain()
        self.assertEqual(self.sdk.inspect(package)["id"], "lab.gain")
        for grant in (False, 1, "true"):
            with self.assertRaises(PermissionError):
                self.sdk.run(package, [20], allow_run=grant)
        self.assertEqual(self.sdk.run(package, [20], allow_run=True), {"result": 42})
        with self.assertRaises(PermissionError):
            self.sdk.run(package, [20])
        for args in ([], [1, 2], ["20"], [True]):
            with self.assertRaises(SdkError):
                self.sdk.run(package, args, allow_run=True)
        with self.assertRaises(ValueError):
            self.sdk.run(package, [float("nan")], allow_run=True)

    def test_build_and_inspect_do_not_run_function(self):
        # Arithmetic at the harness's default x=0 would fail if implicitly executed.
        source = self.root / "inverse.py"
        source.write_text("def inverse(x: float) -> float:\n    return 1.0 / x\n", encoding="utf-8")
        self.sdk.build("python", source.name, "inverse.onmp",
                       id="lab.inverse", version=1, ja="逆数", en="Inverse")
        self.assertEqual(self.sdk.inspect("inverse.onmp")["id"], "lab.inverse")
        with self.assertRaisesRegex(SdkError, "DIV_ZERO"):
            self.sdk.run("inverse.onmp", [0], allow_run=True)

    def test_pack_versioned_dependencies_and_insert_snapshot(self):
        project = (ROOT / "examples/phase25/calibration.onm").read_bytes()
        (self.root / "校正.onm").write_bytes(project)
        sdk = Sdk(CLI, self.root, lang="en")
        sdk.pack("校正.onm", "pressure", 2, "pressure.onmp",
                 id="lab.pressure", version=3, ja="圧力", en="Pressure")
        info = sdk.inspect("pressure.onmp")
        self.assertEqual(info["entry"], {"id": "pressure", "version": 2})
        self.assertEqual(info["version"], 3)
        self.assertEqual(sdk.run("pressure.onmp", [12.5], allow_run=True), {"result": 50})
        with self.assertRaises(PermissionError):
            sdk.insert("pressure.onmp", "校正.onm", [12.5], "host.onm")
        self.assertFalse((self.root / "host.onm").exists())
        sdk.insert("pressure.onmp", "校正.onm", [12.5], "host.onm", allow_pure=True)
        host = json.loads((self.root / "host.onm").read_bytes())
        self.assertGreater(len(host["subgraphs"]), len(json.loads(project)["subgraphs"]))
        self.assertEqual((self.root / "校正.onm").read_bytes(), project)
        with self.assertRaises(PermissionError):
            sdk.run("pressure.onmp", [12.5])

    def test_scope_blocks_read_and_write_outside_root(self):
        outside = self.root.parent / "outside.onmp"
        outside.write_bytes((self.root / self.make_gain()).read_bytes())
        for path in (outside, "../outside.onmp"):
            with self.assertRaises(ValueError):
                self.sdk.inspect(path)
        source = self.root / "gain.py"
        source.write_text("def gain(x: float) -> float:\n    return x * 2.0\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            self.sdk.build("python", source.name, "../escape.onmp",
                           id="lab.gain", version=1, ja="倍率", en="Gain")
        self.assertFalse((self.root.parent / "escape.onmp").exists())

    def test_symlink_cannot_read_outside_root(self):
        outside = self.root.parent / "outside.onmp"
        outside.write_bytes((self.root / self.make_gain()).read_bytes())
        try:
            (self.root / "link.onmp").symlink_to(outside)
        except OSError as error:
            self.skipTest(f"Cannot create symbolic link: {error}")
        with self.assertRaises(ValueError):
            self.sdk.inspect("link.onmp")

    def test_duplicate_keys_and_excess_permissions_are_rejected(self):
        data = json.loads((self.root / self.make_gain()).read_bytes())
        forged = self.root / "invalid.onmp"
        forged.write_text('{"id":"other.id",' + json.dumps(data)[1:], encoding="utf-8")
        with self.assertRaises(SdkError):
            self.sdk.inspect(forged.name)
        data["permissions"] = ["pure", "device"]
        forged.write_text(json.dumps(data), encoding="utf-8")
        with self.assertRaises(SdkError):
            self.sdk.inspect(forged.name)
        with self.assertRaises(SdkError):
            self.sdk.run(forged.name, [20], allow_run=True)

    def test_unsupported_source_is_never_executed(self):
        marker = self.root / "unexpected"
        source = self.root / "unsafe.py"
        source.write_text(f"open({str(marker)!r}, 'w').close()\n", encoding="utf-8")
        with self.assertRaises(SdkError):
            self.sdk.build("python", source.name, "unsafe.onmp",
                           id="lab.unsafe", version=1, ja="拒否", en="Reject")
        self.assertFalse(marker.exists())
        self.assertFalse((self.root / "unsafe.onmp").exists())


if __name__ == "__main__":
    unittest.main()
