"""Run the same CLI contract on a local build or an extracted ONM package."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CLI = (Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/debug" /
       ("onm-cli.exe" if os.name == "nt" else "onm-cli")).resolve()
sample = ROOT / "examples/state"
with tempfile.TemporaryDirectory() as directory:
    work = Path(directory) / "測定 A"
    work.mkdir()
    project = work / "積算.onm"
    project.write_bytes((sample / "accumulator.onm").read_bytes())
    ordinary = subprocess.run([CLI, "run", project], cwd=work, capture_output=True,
                              timeout=30, check=True)
    assert json.loads(ordinary.stdout) == {"total": 1}
    plan = work / "操作.json"
    original = (sample / "steps.json").read_bytes()
    for language in ("ja", "en"):
        cmd = [CLI, "--lang", language, "--jobs", "2", "state", "run", project, plan]
        plan.write_bytes(original)
        result = subprocess.run(cmd, cwd=work, capture_output=True, timeout=30, check=True)
        rows = json.loads(result.stdout.decode("utf-8"))
        assert [r["value"] for r in rows] == [10, 12, 13, 13, 13, 0, 0]
        assert [r["version"] for r in rows] == [1, 2, 3, 4, 4, 5, 5]
        assert [i for i, row in enumerate(rows) if row["event"] is not None] == [0, 1, 2, 5]
        assert plan.read_bytes() == original
        request = json.loads(original)
        request["steps"][0]["op"] = "未定義"
        plan.write_text(json.dumps(request, ensure_ascii=False), encoding="utf-8")
        failure = subprocess.run(cmd, cwd=work, capture_output=True, timeout=30)
        assert failure.returncode == 2 and not failure.stdout
        message = failure.stderr.decode("utf-8")
        assert "[STATE_OPERATION]" in message and "steps[0]/測定A" in message, message
        assert ("未定義" if language == "ja" else "Unknown state operation") in message
        assert project.read_bytes() == (sample / "accumulator.onm").read_bytes()
print("State CLI passed on", sys.platform, CLI.name)
