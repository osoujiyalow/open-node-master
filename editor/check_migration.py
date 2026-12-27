"""Run scenario 12 UI checks against one offline bundle. JSON on stdout, logs on stderr."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

SCENARIOS = {
    "12.1": ["toolbar", "split_view", "panel_viewport", "split_locate", "startup_workflow"],
    "12.2": ["diagram_palette", "migration_workflow"],
    "12.3": ["structure_workflow", "case_workflow", "draw_loop", "draw_sequence",
             "sequence_append", "draw_branch", "wrap_branch", "branch_focus"],
    "12.4": ["call_workflow", "call_type_hint", "call_return"],
}


def run(name):
    path = Path(__file__).with_name(f"test_{name}.py")
    try:
        proc = subprocess.run([sys.executable, str(path)], stdout=sys.stderr, timeout=300)
        status = "pass" if proc.returncode == 0 else "fail"
    except subprocess.TimeoutExpired:
        status = "timeout"
    print(f"{path.name} {status}", file=sys.stderr, flush=True)
    return name, status


def digest():
    return hashlib.sha256(DEFAULT_HTML.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jobs", type=int, choices=(1, 2, 3), default=1)
    args = parser.parse_args()
    if not DEFAULT_HTML.is_file():
        parser.error("Build the offline editor with python3 editor/build.py first.")
    if not shutil.which("chromium"):
        parser.error("Chromium required on PATH.")
    if not __debug__ or os.environ.get("PYTHONOPTIMIZE"):
        parser.error("Run with Python assertions enabled.")
    initial = digest()
    names = [name for group in SCENARIOS.values() for name in group]
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        results = dict(pool.map(run, names))
    unchanged = initial == digest()
    report = {
        "bundle": DEFAULT_HTML.name,
        "sha256": initial,
        "same_bundle_at_end": unchanged,
        "system": platform.system(),
        "browser": subprocess.check_output(["chromium", "--version"], text=True).strip(),
        "automated": {key: {name: results[name] for name in group}
                      for key, group in SCENARIOS.items()},
        "not_assessed_by_runner": ["experienced_user", "native_windows_ime", "physical_hardware"],
    }
    print(json.dumps(report, indent=2))
    return 0 if unchanged and all(status == "pass" for status in results.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
