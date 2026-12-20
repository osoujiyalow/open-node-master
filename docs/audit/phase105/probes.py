"""Non-destructive Phase 10 audit probes. Run after cargo build --locked -p onm-cli."""
import csv
import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[3]
CLI = ROOT / "target/debug" / ("onm-cli.exe" if os.name == "nt" else "onm-cli")


def invoke(*args):
    p = subprocess.run([CLI, "--lang", "en", *args], capture_output=True,
                       encoding="utf8", timeout=15)
    return {"exit": p.returncode, "diagnostic": p.stderr.splitlines()[:1],
            "stdout": p.stdout.strip()[:550]}


def write(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False), encoding="utf8")
    return path


def audit(d):
    results = {}
    plan = json.loads((ROOT/"examples/daq/analog.json").read_text(encoding="utf8"))
    for key, channels, count in [("ordered",["ai1","ai0"],2), ("duplicate",["ai0","ai0"],2),
                                 ("mixed",["ai0","di0"],2), ("empty",["ai0"],0)]:
        plan.update(channels=channels, samples=count)
        results[key] = invoke("daq","simulate",write(d/"plan.json",plan))
    source = ROOT / "examples/daq/synchronized.onm"
    graph = json.loads(source.read_text(encoding="utf8"))
    nodes = graph["graph"]["nodes"]
    nodes[2]["op"]["acquire"]["plan"]["deadline_ms"] = 51
    for order in ["voltage_first", "digital_first"]:
        path = d / (order + ".csv")
        observed = invoke("daq", "record", write(d/"task.onm", graph), path)
        with path.open(encoding="utf8") as f:
            times = {}
            for row in csv.DictReader(f):
                times.setdefault(row["channel"], []).append(float(row["time_ms"]))
        observed["last_sample_ms"] = {key: max(values) for key, values in times.items()}
        results[order] = observed
        nodes[0], nodes[2] = nodes[2], nodes[0]
    for label, data in [("headerless", "0,1.25\n1,2.50\n"),
                        ("with_header", "time_s,value\n0,1.25\n1,2.50\n"),
                        ("wide_integer", "time_ms,value\n0,9007199254740993\n")]:
        table, dest = d/"samples.csv", d/(label+".onm")
        table.write_text(data, encoding="utf8")
        result = invoke("bridge", "convert", "csv", table, "onm", dest)
        if dest.is_file():
            obj = json.loads(dest.read_text(encoding="utf8"))
            result["values"] = next(n["op"]["constant"] for n in obj["graph"]["nodes"]
                                     if n["id"] == "value0")
        results[label] = result
    p = json.loads((ROOT / "examples/bilingual.onm").read_text(encoding="utf8"))
    p["graph"]["nodes"][0]["extension"] = {"x": [1, 2]}
    results["unknown_key"] = invoke("check", write(d/"extension.onm", p))
    del p["graph"]["nodes"][0]["extension"]
    p["graph"]["nodes"][0]["op"]["constant"] = "A😀B"
    results["utf8"] = invoke("run", write(d/"utf8.onm", p))
    results["utf8"].pop("diagnostic")
    results["timeout"] = invoke("daq", "simulate", ROOT/"examples/daq/timeout.json")
    return results


if __name__ == "__main__":
    with TemporaryDirectory() as work:
        print(json.dumps(audit(Path(work)), ensure_ascii=False, indent=2))
