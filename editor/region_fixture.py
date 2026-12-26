"""Isolated versions of the same region for parent diagram editing tests."""


def ref(version):
    return {"id": "処理", "version": version}


def fixture(kind):
    selector, spec = {
        "branch": (True, {"when_true": ref(1), "when_false": ref(2)}),
        "text_branch": ("停止", {"arms": {"測定開始": ref(1), "停止": ref(2)}, "default": ref(3)}),
        "sequence": (10, {"steps": [ref(1)], "cleanup": ref(2)}),
    }[kind]
    base = {"param": {"index": 0, "ty": "number"}} if kind == "sequence" else {"constant": 10}
    # Every definition has the same local IDs. Only the displayed version may change.
    bodies = [{**ref(v), "output": "sum", "graph": {"nodes": [
        {"id": "base", "op": base},
        {"id": "旧値", "op": {"constant": v}},
        {"id": "補正", "op": {"constant": 7}},
        {"id": "flag", "op": {"constant": True}},
        {"id": "sum", "op": "add", "inputs": ["base", "旧値"]},
    ]}} for v in range(1, 4 if kind == "text_branch" else 3)]
    return {"schema_version": 2, "layout": {}, "subgraphs": bodies, "graph": {"nodes": [
        {"id": "selector", "op": {"constant": selector}},
        {"id": "region", "op": {kind: spec}, "inputs": ["selector"]},
        {"id": "out", "op": "display", "inputs": ["region"]},
    ]}}


def operands(doc, version):
    body, = [d for d in doc["subgraphs"] if d["version"] == version]
    return next(n["inputs"] for n in body["graph"]["nodes"] if n["id"] == "sum")
