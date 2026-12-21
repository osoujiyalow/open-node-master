"""Run with python schemas/test_schema.py (requires jsonschema >= 4.18)."""

import json
from pathlib import Path
import unittest

from jsonschema import Draft202012Validator


HERE = Path(__file__).resolve().parent
REF = {"id": "測定", "version": 1}


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def project(version, *ops):
    return {
        "schema_version": version,
        "graph": {"nodes": [{"id": str(i), "op": op} for i, op in enumerate(ops)]},
        "subgraphs": [],
        "layout": {},
    }


class SchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.validators = {}
        for version in (1, 2):
            schema = read(HERE / f"onm-v{version}.schema.json")
            Draft202012Validator.check_schema(schema)
            cls.validators[version] = Draft202012Validator(schema)

    def test_repository_examples_in_both_versions(self):
        examples = sorted((HERE.parent / "examples").rglob("*.onm"))
        self.assertTrue(examples)
        for path in examples:
            with self.subTest(example=path.name):
                data = read(path)
                self.validators[data["schema_version"]].validate(data)
                for version, validator in self.validators.items():
                    converted = {**project(version), **data, "schema_version": version}
                    def requires_v2(node):
                        op = node["op"]
                        return isinstance(op, dict) and (
                            bool({"acquire", "cast", "pipeline", "stream_tap", "periodic", "timing_tap"} & op.keys())
                            or isinstance(op.get("constant"), dict)
                        )

                    if version == 1 and any(map(requires_v2, data["graph"]["nodes"])):
                        self.assertFalse(validator.is_valid(converted))
                    else:
                        validator.validate(converted)

    def test_version_and_required_sections(self):
        for version, validator in self.validators.items():
            doc = project(version)
            validator.validate(doc)
            for key in doc:
                with self.subTest(version=version, missing=key):
                    partial = doc.copy()
                    del partial[key]
                    self.assertEqual(
                        validator.is_valid(partial),
                        version == 1 and key in ("subgraphs", "layout"),
                    )
            for wrong in (0, 3 - version, 3, str(version), True):
                self.assertFalse(validator.is_valid(dict(doc, schema_version=wrong)))
        self.validators[1].validate({"schema_version": 1, "graph": {"nodes": []}})

    def test_all_operation_shapes(self):
        # Structural validation only. These nodes intentionally lack wiring.
        ops = [
            "history", "array", "size", "index", "append", "sum", "subtract",
            "add", "multiply", "divide", "greater", "concat", "length",
            "byte_length", "display",
            {"constant": [1, -2.5]},
            {"param": {"index": 0, "ty": "number", "default": 0}},
            {"call": REF},
            {"port": {"id": "secondary"}},
            {"for_loop": {"body": REF}},
            {"while_loop": {"body": REF, "max_iterations": 10}},
            {"sequence": {"steps": [REF], "cleanup": REF}},
            {"case": {"arms": {"一": True, "two": "二"}, "default": False}},
        ]
        self.assertEqual(len(ops), 23)
        for version, validator in self.validators.items():
            validator.validate(project(version, *ops))
            validator.validate(project(version, {"sequence": {"steps": []}}))
            validator.validate(project(version, {"sequence": {"steps": [], "cleanup": None}}))

    def test_subgraphs_and_layout(self):
        for version, validator in self.validators.items():
            doc = project(version, {"call": REF})
            doc["layout"] = {"onm3": {"main": {"0": {"x": -1}}}, "extras": [None, True]}
            args = [
                {"param": {"index": 0, "ty": "text"}},
                {"param": {"index": 1, "ty": "array", "default": []}},
                {"param": {"index": 2, "ty": "bool", "default": None}},
            ]
            sub = {**REF, "output": "0", "graph": project(version, *args)["graph"]}
            doc["subgraphs"] = [sub]
            validator.validate(doc)
            sub.update(exports=["1"], stop=None)
            validator.validate(doc)
            sub.update(stop="2")
            validator.validate(doc)
            for key in ("id", "version", "graph", "output"):
                partial = sub.copy()
                del partial[key]
                self.assertFalse(validator.is_valid(dict(doc, subgraphs=[partial])))
            for invalid in ({"stop": True}, {"exports": [2]}, {"extra": 1}):
                self.assertFalse(validator.is_valid(dict(doc, subgraphs=[{**sub, **invalid}])))

    def test_reject_invalid_fields(self):
        for version, validator in self.validators.items():
            doc = project(version, "display")
            for changes in ({"unknown": 0}, {"layout": []}, {"subgraphs": None},
                            {"graph": {}}, {"graph": {"nodes": [], "edges": []}}):
                self.assertFalse(validator.is_valid({**doc, **changes}))
            for node in ({"id": "x"}, {"op": "display"}, {"id": 3, "op": "size"},
                         {"id": "x", "op": "size", "label": None},
                         {"id": "x", "op": "size", "after": [0]},
                         {"id": "x", "op": "size", "inputs": "id"},
                         {"id": "x", "op": "size", "other": 1}):
                self.assertFalse(validator.is_valid(dict(doc, graph={"nodes": [node]})))

    def test_reject_malformed_operations(self):
        bad_ops = [
            "unknown", "constant", {}, {"unknown": 1}, {"constant": 1, "call": REF},
            {"constant": [False]}, {"constant": [[1]]}, {"constant": None},
            {"constant": 10**310}, {"call": {"id": "x"}},
            {"call": dict(REF, version=-1)}, {"call": dict(REF, version=2**32)},
            {"call": dict(REF, typo=0)}, {"port": {"id": 0}},
            {"param": {"index": -1, "ty": "number"}},
            {"param": {"index": 0.5, "ty": "number"}},
            {"param": {"index": 2**64, "ty": "text"}},
            {"param": {"index": 0, "ty": "integer"}},
            {"param": {"index": 0, "ty": "array", "default": ["bad"]}},
            {"for_loop": {"body": REF, "extra": 1}},
            {"while_loop": {"body": REF}},
            {"while_loop": {"body": REF, "max_iterations": 2**32}},
            {"sequence": {"steps": ["id"]}},
            {"sequence": {"steps": [], "cleanup": {}}},
            {"case": {"arms": {}}}, {"case": {"arms": {"x": None}, "default": 0}},
        ]
        for version, validator in self.validators.items():
            for op in bad_ops:
                with self.subTest(version=version, op=op):
                    self.assertFalse(validator.is_valid(project(version, op)))


if __name__ == "__main__":
    unittest.main()
