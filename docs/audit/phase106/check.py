"""Replay the original Phase 10.5 CLI probes with a fresh output directory."""
import csv
import importlib.util
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

source = Path(__file__).resolve().parents[1] / "phase105" / "probes.py"
spec = importlib.util.spec_from_file_location("phase105", source)
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)
if len(sys.argv) > 1:
    probe.CLI = Path(sys.argv[1]).resolve()

with TemporaryDirectory() as work:
    root = Path(work)
    results = probe.audit(root)
    for order in ("voltage_first", "digital_first"):
        result = results[order]
        assert result["exit"] != 0 and "TIMEOUT" in result["diagnostic"][0], result
        assert not result["stdout"], result
        assert result["last_sample_ms"] == {"ai0": 50, "di0": 50}, result
        with (root / (order + ".csv")).open(encoding="utf8") as f:
            channels = [row["channel"] for row in csv.DictReader(f)]
        assert channels.count("ai0") == 10 and channels.count("di0") == 5
    result = results["wide_integer"]
    assert result["exit"] != 0 and "PRECISION" in result["diagnostic"][0], result
    assert not (root / "wide_integer.onm").exists()
    assert results["with_header"]["values"] == [1.25, 2.5]
    print(json.dumps(results, ensure_ascii=False, indent=2))
