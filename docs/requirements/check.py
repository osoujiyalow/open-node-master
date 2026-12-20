"""Check catalogue integrity from any working directory."""
import json
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parent
data = json.loads((root / "feature-list.json").read_text(encoding="utf8"))
sources = json.loads((root.parent / "research/labview/sources.json").read_text(encoding="utf8"))
matrix = (root / "feature-matrix.md").read_text(encoding="utf8")
domains = {d["code"]: d for d in data["domains"]}
assert len(domains) == len(data["domains"])
for domain in domains.values():
    assert set(domain["sources"]) <= set(sources) | {"OWN"}
    assert domain["priority"] in {"P0", "P1", "P2", "P3"}
ids = set()
totals = Counter()
for row in data["features"]:
    key = row["id"]
    code, number = key.split("-")
    assert key not in ids and len(number) == 3 and number.isdecimal(), key
    ids.add(key)
    totals[domains[code]["priority"]] += 1
    assert matrix.count(f"{key} | {row['name']} | {row['status']}\n") == 1, key
    assert ("interface" in row) == ("acceptance" in row)
assert len(ids) == sum(line.count(" | ") == 2 and not line.startswith("ID ") for line in matrix.splitlines())
print(len(domains), len(ids), sorted(totals.items()))

details = (root / "operation-specs.md").read_text(encoding="utf8")
refs = json.loads((root.parent / "research/labview/detail-sources.json").read_text(encoding="utf8"))
covered = set()
for item in data["features"]:
    key = item["id"]
    if "interface" not in item:
        assert "failure" not in item
        continue
    covered.add(key)
    section = details.split("## " + key + "　" + item["name"], 1)[1].split("## ", 1)[0]
    for field in ("interface", "failure", "acceptance"):
        assert item[field].strip() and item[field] in section, key
    if key in refs:
        assert refs[key].startswith("https://www.ni.com/") and refs[key] in section, key
    else:
        assert "ONM独自案" in section, key
assert set(refs) <= covered
assert details.count("## ") == len(covered)
assert all(key in covered for key in ids if key.split("-")[0] in {"CTL","TIM","ERR","SYN","EVT","VAR","DAQ","TYP","NUM","LOG","ARR","STR","SUB"})
print("specs", len(covered), "linked", len(refs), "remaining", len(ids - covered))
