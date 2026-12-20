"""Validate the frozen Phase 10 assessment and produce a standalone local report."""
import argparse
import csv
import json
from collections import Counter
from functools import lru_cache
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BASE = "5589e6759e6504f6f7222002a21472f0b4709ea3"
LABEL = {"Y":"充足確認", "P":"部分実装", "N":"未実装"}
FIELDS = ("id","name","domain","priority","status","assessment","evidence","interface","failure","acceptance")


@lru_cache(None)
def lines(file):
    p = (ROOT / file).resolve()
    assert ROOT in p.parents and p.is_file(), file
    return len(p.read_text(encoding="utf8").splitlines())


def read():
    data = json.loads((ROOT/"docs/requirements/feature-list.json").read_text(encoding="utf8"))
    domains = {d["code"]:d for d in data["domains"]}
    features = {d["id"]:d for d in data["features"]}
    assert len(domains) == 31 and len(features) == len(data["features"]) == 454
    audit = {}
    with (HERE/"assessment.tsv").open(encoding="utf8",newline="") as f:
        for key, status, evidence, note in csv.reader(f, delimiter="\t",quoting=csv.QUOTE_NONE):
            assert key not in audit and key in features and status in LABEL and note.strip(), key
            assert evidence != "-" or status == "N", key
            if evidence != "-":
                for ref in evidence.split(";"):
                    path, _, num = ref.partition(":")
                    size = lines(path)
                    assert not num or 1 <= int(num) <= size, (key, ref, size)
            feat = features[key]
            group = domains[key.split("-")[0]]
            audit[key] = {**feat,"domain":group["domain"],"priority":group["priority"],
                          "status":LABEL[status],"assessment":note,"evidence":evidence}
    assert audit.keys() == features.keys(), sorted(audit.keys() ^ features.keys())
    return [{k:audit[key][k] for k in FIELDS} for key in features]


def summary(rows):
    counts = Counter((r["priority"],r["status"]) for r in rows)
    for p in ["P0","P1","P2","P3"]:
        print(p, *(counts[p,k] for k in LABEL.values()))
    print("total",Counter(r["status"] for r in rows))


def export(out, rows):
    out.mkdir(parents=True,exist_ok=True)
    target = out / "ONM-Phase10.5"
    body = json.dumps(dict(commit=BASE,features=rows),ensure_ascii=False,indent=2)
    Path(str(target)+".json").write_text(body+"\n",encoding="utf8")
    with Path(str(target)+".csv").open("w",encoding="utf-8-sig",newline="") as f:
        w = csv.writer(f)
        w.writerow(["ID","機能","分野","優先度","判定","確認結果と不足","根拠","入出力","異常・境界","合格条件"])
        for row in rows:
            w.writerow([("'" if row[k].lstrip().startswith(("=","+","-","@")) and row[k]!="-" else "")+row[k] for k in FIELDS])
    page = (HERE/"report.html.in").read_text(encoding="utf8")
    assert page.count("/*DATA*/")==1
    Path(str(target)+".html").write_text(page.replace("/*DATA*/",body.replace("<","\\u003c")),encoding="utf8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out",type=Path,default=ROOT/"target/audit")
    table=read()
    summary(table)
    export(parser.parse_args().out, table)
