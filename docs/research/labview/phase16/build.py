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
review = json.loads((root / "review.json").read_text(encoding="utf8"))
by_id = {x["id"]: x for x in review}
assert len(review) == len(by_id) == 104
assert set(by_id) == {r["id"] for r in rows if r["status"] in {"差異", "未確認"}}
additional = json.loads((root.parents[2] / "requirements/additional-reviews.json").read_text(encoding="utf8"))
updates = {entry["id"]: entry for entry in additional}
assert len(additional) == len(updates) and set(updates) <= set(by_id)
prior = {x["source"] for x in review}
for entry in additional:
    url = urlsplit(entry["url"])
    assert url.scheme == "https" and url.hostname == "forums.ni.com"
    assert entry["note"].strip() and entry["url"] not in prior
for r in rows:
    if r["id"] in updates:
        r["addition"] = updates[r["id"]]
    if r["id"] in by_id:
        item = by_id[r["id"]]
        assert item["reason"].strip() and item["test"].strip()
        if r["status"] == "未確認":
            assert item["action"] == "再調査" and item["source"]
            assert item["finding"] in {"未確認", "共通", "差異", "部分"}
        else:
            assert item["action"] in {"維持", "拡張", "変更", "保留"}, item
            assert bool(item["feedback"]) == bool(item["source"]), item
        for link in [item["source"], item.get("extra")]:
            if link:
                assert urlsplit(link).scheme == "https" and urlsplit(link).hostname, item
        r.update(item)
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
