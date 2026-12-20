"""Local ONM SDK adapter. The trusted CLI handles all parsing and graph execution.

Give each session a private work directory. Path checks prevent accidental
escapes, but are not a sandbox against concurrent filesystem changes.
"""
import json
import os
from pathlib import Path
import subprocess
import math
import sys


class SdkError(RuntimeError):
    """An ONM command failed. The CLI diagnostic is available as the message."""


class Sdk:
    """Use a specific CLI executable and paths relative to one work directory."""

    def __init__(self, cli, root, *, lang="ja"):
        binary = Path(cli)
        if not binary.is_absolute():
            raise ValueError("Specify an absolute path to the local onm-cli executable")
        self._cli = binary.resolve(strict=True)
        expected = "onm-cli.exe" if os.name == "nt" else "onm-cli"
        if not self._cli.is_file() or self._cli.name != expected:
            raise ValueError("Expected a native CLI executable")
        self._root = Path(root).resolve(strict=True)
        if not self._root.is_dir():
            raise NotADirectoryError(self._root)
        if lang not in ("ja", "en"):
            raise ValueError("lang must be ja or en")
        self._lang = lang

    def _path(self, name, *, output=False):
        relative = Path(name)
        if relative.anchor or not relative.name or ".." in relative.parts:
            raise ValueError("Expected a relative path within the SDK directory")
        path = self._root / relative
        parent = path.parent.resolve(strict=True)
        if not parent.is_relative_to(self._root) or path.is_symlink():
            raise ValueError("Path outside the SDK directory or symbolic link")
        if not output and not path.is_file():
            raise FileNotFoundError(path)
        return parent / path.name

    def _invoke(self, *args):
        result = subprocess.run(
            [self._cli, "--lang", self._lang, "plugin", *args],
            stdin=subprocess.DEVNULL, capture_output=True, encoding="utf-8",
            timeout=30, check=False,
        )
        if result.returncode:
            raise SdkError(result.stderr.strip() or f"CLI exit {result.returncode}")
        return json.loads(result.stdout)

    def inspect(self, package):
        """Return the validated manifest and signature without running a graph."""
        return self._invoke("inspect", self._path(package))

    def build(self, language, source, dest, *, id, version, ja, en):
        """Convert a supported pure source function to a new package, without execution."""
        if language not in ("python", "rust"):
            raise ValueError("language must be python or rust")
        return self._invoke(
            "build", language, self._path(source), id, str(version), ja, en,
            self._path(dest, output=True),
        )

    def pack(self, project, entry, entry_version, dest, *, id, version, ja, en):
        """Package a fixed-version entry and its ONM dependencies without execution."""
        return self._invoke(
            "pack", self._path(project), entry, str(entry_version), id, str(version),
            ja, en, self._path(dest, output=True),
        )

    @staticmethod
    def _arguments(args):
        if not isinstance(args, list):
            raise TypeError("Expected a list of positional ONM arguments")
        return json.dumps(args, ensure_ascii=False, allow_nan=False, separators=(",", ":"))

    def run(self, package, args, *, allow_run=False):
        """Run this one pure package only with an explicit, per-call grant."""
        if allow_run is not True:
            raise PermissionError("Pass allow_run=True to run the selected pure package")
        return self._invoke("run", self._path(package), self._arguments(args), "--allow-pure")

    def insert(self, package, base, args, dest, *, allow_pure=False):
        """Link into a new project without granting permission to execute it."""
        if allow_pure is not True:
            raise PermissionError("Pass allow_pure=True to link the selected pure package")
        return self._invoke(
            "insert", self._path(package), self._path(base), self._arguments(args),
            self._path(dest, output=True), "--allow-pure",
        )


# Static adapter code only. The request travels on stdin, never as source.
_WORKER = """
import json, math, sys
name, args = json.load(sys.stdin)
functions = {"double_i32": lambda x: x * 2, "sqrt": math.sqrt, "hypot": math.hypot}
try:
    value = functions[name](*args)
    if name == "double_i32" and not -(2**31) <= value < 2**31:
        raise OverflowError
    print(json.dumps(value, allow_nan=False))
except (ValueError, OverflowError):
    sys.exit(2)
"""


def call_python(name, args, *, allow_python=False, timeout=5):
    """Call a fixed adapter in a fresh copy of this trusted interpreter."""
    if allow_python is not True:
        raise PermissionError("Pass allow_python=True for this call")
    arity = {"double_i32": 1, "sqrt": 1, "hypot": 2}
    if name not in arity or type(args) is not list or len(args) != arity[name]:
        raise ValueError("Unknown function or invalid argument count")
    if type(timeout) not in (int, float) or not 0 < timeout <= 10:
        raise ValueError("Timeout must be in (0, 10] seconds")
    if name == "double_i32":
        if type(args[0]) is not int or not -(2**31) <= args[0] < 2**31:
            raise TypeError("Expected an i32")
    elif any(not (type(x) is float and math.isfinite(x)
                  or type(x) is int and abs(x) <= 2**53) for x in args):
        raise TypeError("Expected finite numbers representable as f64")
    env = {"SystemRoot": os.environ["SystemRoot"]} if os.name == "nt" else {}
    try:
        response = subprocess.run(
            [sys.executable, "-I", "-S", "-c", _WORKER],
            input=json.dumps([name, args], allow_nan=False), env=env,
            capture_output=True, encoding="ascii", timeout=timeout, check=False,
        )
    except subprocess.TimeoutExpired as exc:
        raise SdkError("Python worker timed out") from exc
    if response.returncode:
        raise SdkError("Python worker failed or result outside domain")
    return json.loads(response.stdout)
