"""Check the phase 1.6 comparison and export a standalone HTML report."""
import json
import sys
from collections import Counter
from pathlib import Path
from urllib.parse import urlsplit

root = Path(__file__).resolve().parent
catalog = json.loads((root.parents[2] / "requirements/feature-list.json").read_text(encoding="utf8"))
features = {x["id"]: x for x in catalog["features"]}
rows = json.loads((root / "comparison.json").read_text(encoding="utf8"))
assert len(rows) == len(features) == 454
assert {r["id"] for r in rows} == set(features)
for r in rows:
    assert r["status"] in ("差異", "共通", "部分", "独自", "未確認") and r["note"].strip()
    if r["url"]:
        url = urlsplit(r["url"])
        assert url.scheme == "https" and url.hostname.endswith(".ni.com"), r
    else:
        assert r["status"] in ("独自", "未確認"), r
    r.update(features[r["id"]] | {"status": r["status"]})
print(Counter(r["status"] for r in rows))
if len(sys.argv) == 2:
    payload = json.dumps(rows, ensure_ascii=False).replace("<", r"\u003c")
    page = (root / "view.html").read_text(encoding="utf8").replace("/*DATA*/[]", payload)
    with Path(sys.argv[1]).open("x", encoding="utf8") as output:
        output.write(page)
