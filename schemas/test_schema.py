"""Run with python schemas/test_schema.py (requires jsonschema >= 4.18)."""

import json
from pathlib import Path
import unittest

from jsonschema import Draft202012Validator


HERE = Path(__file__).resolve().parent
REF = {"id": "測定", "version": 1}
V2_FIXED_OPS = {
    "iterations": 1,
    "negate": 1, "absolute": 1, "reciprocal": 1,
    "power": 2, "sqrt": 1, "exp": 1, "sin": 1, "cos": 1, "tan": 1,
    "round_even": 1, "ceil": 1, "floor": 1, "random_uniform": 1,
    "make_complex": 2, "split_complex": 1,
    "to_bytes": 1, "from_bytes": 1,
    "utf8_encode": 1, "utf8_decode": 1, "scalar_count": 1, "utf8_size": 1,
    "text_slice": 3, "byte_slice": 3, "text_find": 3, "text_replace": 3, "tensor_find": 3,
    "equal": 2, "not_equal": 2, "less": 2, "less_equal": 2, "greater_equal": 2,
    "clamp": 3, "select": 3,
    "bool_and": 2, "bool_or": 2, "bool_xor": 2, "bool_not": 1, "bool_all": 1,
    "bit_and": 2, "bit_xor": 2, "bit_not": 1, "bit_extract": 3,
    "tensor_stride": 3, "tensor_mask": 2,
    "make_set": 1, "set_count": 1, "set_contains": 2,
    "tensor_shape": 1, "tensor_count": 1, "transpose": 1, "tensor_unique": 1, "tensor_extrema": 1,
}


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
                        if isinstance(op, str):
                            return op in V2_FIXED_OPS or op in ("log", "tensor_stack", "tensor_stack_padded")
                        return isinstance(op, dict) and (
                            bool({"acquire", "cast", "pipeline", "stream_tap", "periodic", "in_range",
                                  "timestamp", "split_timestamp", "array_trip_count", "collect",
                                  "branch", "text_branch",
                                  "path", "bit_set", "fixed_point", "rng_state", "div_rem", "inverse_trig",
                                  "bit_shift", "bit_rotate", "text_case", "text_trim", "bool_tensor",
                                  "timing_tap", "enum_select", "enum_case", "reshape", "nd_index",
                                  "tensor_fill", "tensor_replace", "tensor_reverse", "tensor_channels",
                                  "tensor_slice", "tensor_insert", "tensor_concat",
                                  "tensor_sort", "tensor_rotate", "tensor_delete", "tensor_split"} & op.keys())
                            or "early_exit" in op.get("for_loop", {})
                            or isinstance(op.get("param", {}).get("ty"), dict)
                            or isinstance(op.get("constant"), dict)
                        )

                    graphs = [data["graph"], *(sub["graph"] for sub in data.get("subgraphs", []))]
                    if version == 1 and any(requires_v2(n) for g in graphs for n in g["nodes"]):
                        self.assertFalse(validator.is_valid(converted))
                    else:
                        validator.validate(converted)

    def test_tensor_operations_arity_and_v2_only(self):
        validator = self.validators[2]
        shapes = [["2", "2"], ["0"], ["00", str(2**64 - 1)]]
        indices = [["1", "0"], ["-1"], ["-0", "01"], [str(-(2**63)), str(2**63 - 1)]]
        signed = ["0", "-1", "01", str(-(2**63)), str(2**63 - 1)]
        for op, key, arity, valid in (
            ("reshape", "shape", 1, shapes),
            ("tensor_fill", "shape", 1, shapes),
            ("nd_index", "indices", 1, indices + [[None], [None, "-1"]]),
            ("tensor_replace", "indices", 2, indices),
            ("tensor_reverse", "axis", 1, signed),
            ("tensor_insert", "position", 2, signed),
            ("tensor_concat", "axis", 2, signed),
            ("tensor_rotate", "shift", 1, signed),
            ("tensor_sort", "order", 1, ["ascending", "descending"]),
        ):
            doc = project(2, {op: {key: valid[0]}})
            node = doc["graph"]["nodes"][0]
            self.assertFalse(validator.is_valid(doc))
            for count in range(4):
                node["inputs"] = ["src"] * count
                self.assertEqual(validator.is_valid(doc), count == arity)
            node["inputs"] = ["src"] * arity
            for values in valid:
                node["op"] = {op: {key: values}}
                validator.validate(doc)
                self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
            scalar = isinstance(valid[0], str)
            wrong_shape = ["1"] if scalar else "1"
            for malformed in (None, {}, {key: valid[0], "extra": 1}, {key: []}, {key: wrong_shape}):
                node["op"] = {op: malformed}
                self.assertFalse(validator.is_valid(doc))
            bad = [True, 1, 1.5, "", "+1", "--1", "２", "1.0", "1e2", "1\n", " 1"]
            if key == "shape":
                bad.append("-1")
            if key == "order":
                bad.extend(["Ascending", "descending ", "asc", "1", "昇順"])
            if op != "nd_index":
                bad.append(None)
            for value in bad:
                with self.subTest(op=op, value=value):
                    node["op"] = {op: {key: value if scalar else ["0", value]}}
                    self.assertFalse(validator.is_valid(doc))

    def test_find_outputs_are_runtime_only(self):
        for version, validator in self.validators.items():
            for ty in ("index_option", {"index_option": "u64"}):
                param = {"param": {"index": 0, "ty": ty}}
                self.assertFalse(validator.is_valid(project(version, param)))
            for index in ("0", None):
                value = {"index": index}
                for op in (
                    {"constant": value},
                    {"param": {"index": 0, "ty": "number", "default": value}},
                    {"case": {"arms": {"検索": value}, "default": 0}},
                ):
                    with self.subTest(version=version, op=op):
                        self.assertFalse(validator.is_valid(project(version, op)))

    def test_tensor_extrema_ports(self):
        ports = [{"port": {"id": key}} for key in ("max_index", "min", "min_index")]
        for version, validator in self.validators.items():
            # The existing port names remain usable independently in both versions.
            validator.validate(project(version, *ports))
            doc = project(version, "tensor_extrema", *ports)
            source, *outputs = doc["graph"]["nodes"]
            source["inputs"] = ["src"]
            for output in outputs:
                output["inputs"] = [source["id"]]
            self.assertEqual(validator.is_valid(doc), version == 2)
            source["op"] = {"tensor_extrema": {"ports": ports}}
            self.assertFalse(validator.is_valid(doc))

    def test_tensor_channels(self):
        validator = self.validators[2]
        spec = {"count": "1024"}
        doc = project(2, {"tensor_channels": spec}, {"port": {"id": "ch1023"}})
        source, last = doc["graph"]["nodes"]
        last["inputs"] = [source["id"]]
        self.assertFalse(validator.is_valid(doc))
        for count in range(3):
            source["inputs"] = ["tensor"] * count
            self.assertEqual(validator.is_valid(doc), count == 1)
        source["inputs"] = ["tensor"]
        self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
        doc["graph"]["nodes"].pop()
        for n in (1, 9, 10, 99, 100, 999, 1000, 1009, 1010, 1019, 1020, 1024):
            spec["count"] = str(n)
            validator.validate(doc)
        for bad in (None, True, 1, "", "0", "01", "0001", "+1", "-1", "２", "1.0", "1e0",
                    "1\n", " 1", "1025", "1030", "1100", "9999", str(2**64)):
            with self.subTest(count=bad):
                spec["count"] = bad
                self.assertFalse(validator.is_valid(doc))
        for bad in (None, {}, {"count": "2", "ports": ["ch1"]}):
            source["op"] = {"tensor_channels": bad}
            self.assertFalse(validator.is_valid(doc))

    def test_tensor_delete_and_split(self):
        port = {"port": {"id": "removed"}}
        # The secondary result uses the ordinary named port in both versions.
        for version, validator in self.validators.items():
            validator.validate(project(version, port))
        validator = self.validators[2]
        for op, valid in (
            ("tensor_delete", [
                {"start": "0", "count": "0"},
                {"start": str(-(2**63)), "count": str(2**64 - 1)},
            ]),
            ("tensor_split", [
                {"direction": "row", "position": "-1"},
                {"direction": "column", "position": str(2**63 - 1)},
            ]),
        ):
            doc = project(2, {op: valid[0]}, port)
            node, removed = doc["graph"]["nodes"]
            removed["inputs"] = [node["id"]]
            self.assertFalse(validator.is_valid(doc))
            for count in range(3):
                node["inputs"] = ["src"] * count
                self.assertEqual(validator.is_valid(doc), count == 1)
            node["inputs"] = ["src"]
            for spec in valid:
                node["op"] = {op: spec}
                validator.validate(doc)
                self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
            base = valid[0]
            partial = [{k: v} for k, v in base.items()]
            for bad in (None, {}, dict(base, removed="extra"), *partial):
                node["op"] = {op: bad}
                self.assertFalse(validator.is_valid(doc))
            for key in base:
                invalid = [True, 1, None, "", ["1"], "+1", "1.5", "１", "1\n"]
                if key == "direction":
                    invalid.extend(["rows", "Column", "column ", "0"])
                if key == "count":
                    invalid.extend(["-1", "-0"])
                for value in invalid:
                    with self.subTest(op=op, key=key, value=value):
                        node["op"] = {op: {**base, key: value}}
                        self.assertFalse(validator.is_valid(doc))

    def test_tensor_slice(self):
        validator = self.validators[2]
        spec = {"starts": ["-1", "0"], "counts": ["0", None]}
        doc = project(2, {"tensor_slice": spec})
        node = doc["graph"]["nodes"][0]
        self.assertFalse(validator.is_valid(doc))
        for count in range(3):
            node["inputs"] = ["src"] * count
            self.assertEqual(validator.is_valid(doc), count == 1)
        node["inputs"] = ["src"]
        self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
        for counts in ([None, None], ["00", str(2**64 - 1)]):
            node["op"] = {"tensor_slice": dict(spec, counts=counts)}
            validator.validate(doc)
        for invalid in (
            None, {"starts": ["0"]}, {"counts": [None]}, dict(spec, extra=True),
            dict(spec, starts=[]), dict(spec, counts=[]), dict(spec, counts=None),
            dict(spec, starts=[None, "0"]), dict(spec, counts=["-1", None]),
        ):
            node["op"] = {"tensor_slice": invalid}
            self.assertFalse(validator.is_valid(doc))
        for key in spec:
            for value in (1, True, "1.5", "３", "+1", "1\n", " 1", "1e0", ""):
                with self.subTest(key=key, value=value):
                    node["op"] = {"tensor_slice": {**spec, key: ["0", value]}}
                    self.assertFalse(validator.is_valid(doc))

    def test_unary_integer_configuration(self):
        # Width zero is structurally valid so ONM can diagnose it at the node.
        for op, key, valid, invalid in (
            ("bit_set", "width", (0, 1, 4, 2**32 - 1), (-1, 2**32)),
            ("fixed_point", "fraction_bits", (0, 2, 7, 15, 31, 63), (-1, 64, 255)),
        ):
            for version, validator in self.validators.items():
                doc = project(version, {op: {key: valid[1]}})
                node = doc["graph"]["nodes"][0]
                self.assertFalse(validator.is_valid(doc))
                for count in range(3):
                    node["inputs"] = ["src"] * count
                    self.assertEqual(validator.is_valid(doc), version == 2 and count == 1)
                node["inputs"] = ["src"]
                for n in valid:
                    node["op"] = {op: {key: n}}
                    self.assertEqual(validator.is_valid(doc), version == 2)
                for n in (*invalid, 1.5, "2", None, True):
                    node["op"] = {op: {key: n}}
                    self.assertFalse(validator.is_valid(doc))
                for bad in (op, {op: None}, {op: {}}, {op: {key: 2, "dtype": "i8"}}):
                    node["op"] = bad
                    self.assertFalse(validator.is_valid(doc))

    def test_set_graphs_and_runtime_only_values(self):
        for data in ([], ["2", "1", "2"]):
            shape = [str(len(data))]
            numbers = [{"constant": {"dtype": "u8", "values": data}}, {"reshape": {"shape": shape}}]
            flags = [{"bool_tensor": {"shape": shape, "values": [n == "1" for n in data]}}]
            for inputs, needle in ((numbers, {"dtype": "u8", "value": "1"}), (flags, True)):
                doc = project(2, *inputs, {"constant": needle}, "make_set", "set_count", "set_contains")
                nodes = doc["graph"]["nodes"]
                if len(inputs) == 2:
                    nodes[1]["inputs"] = [nodes[0]["id"]]
                source, item, make, count, contains = nodes[-5:]
                make["inputs"] = [source["id"]]
                count["inputs"] = [make["id"]]
                contains["inputs"] = [make["id"], item["id"]]
                self.validators[2].validate(doc)
        for ty, value in (
            ({"set": "u8"}, {"set": {"dtype": "u8", "values": ["2", "1"]}}),
            ("bool_set", {"bool_set": [True, False]}),
        ):
            for version, validator in self.validators.items():
                for op in (
                    {"constant": value}, {"param": {"index": 0, "ty": ty}},
                    {"param": {"index": 0, "ty": "array", "default": value}},
                ):
                    self.assertFalse(validator.is_valid(project(version, op)))

    def test_bytes_round_trip_graph_and_runtime_only_values(self):
        for data in ([], [0, 255, 0]):
            doc = project(2, {"constant": {"dtype": "u8", "values": list(map(str, data))}},
                          {"reshape": {"shape": [str(len(data))]}}, "to_bytes", "from_bytes")
            nodes = doc["graph"]["nodes"]
            for source, target in zip(nodes, nodes[1:]):
                target["inputs"] = [source["id"]]
            self.validators[2].validate(doc)
            value = {"bytes": data}
            for version, validator in self.validators.items():
                for op in (
                    {"constant": value}, {"param": {"index": 0, "ty": "bytes"}},
                    {"param": {"index": 0, "ty": "array", "default": value}},
                ):
                    self.assertFalse(validator.is_valid(project(version, op)))

    def test_timestamp_and_nanos_port(self):
        port = {"port": {"id": "nanos"}}
        doc = project(2, {"constant": {"dtype": "i64", "value": "2082844800"}},
                      {"constant": {"dtype": "u32", "value": "500000000"}},
                      {"timestamp": {"epoch": "legacy1904"}},
                      {"split_timestamp": {"epoch": "unix1970"}}, port)
        seconds, nanos, make, split, fraction = doc["graph"]["nodes"]
        make["inputs"] = [seconds["id"], nanos["id"]]
        split["inputs"] = [make["id"]]
        fraction["inputs"] = [split["id"]]
        self.validators[2].validate(doc)
        value = {"seconds": "0", "nanos": 500000000}
        for version, validator in self.validators.items():
            validator.validate(project(version, port))
            for op in (
                {"constant": value}, {"constant": {"timestamp": value}},
                {"param": {"index": 0, "ty": "timestamp"}},
                {"param": {"index": 0, "ty": "number", "default": value}},
            ):
                self.assertFalse(validator.is_valid(project(version, op)))

    def test_path_uses_text_input_and_runtime_only_output(self):
        validator = self.validators[2]
        for style, text in (("posix", "../計測"), ("windows", r"C:\計測\..\data")):
            spec = {"style": style}
            doc = project(2, {"constant": text}, {"path": spec})
            source, path = doc["graph"]["nodes"]
            path["inputs"] = [source["id"]]
            validator.validate(doc)
            spec["input"] = text
            self.assertFalse(validator.is_valid(doc))
            result = {"text": text, "style": style, "absolute": style == "windows"}
            for op in (
                {"constant": result}, {"constant": {"path": result}},
                {"param": {"index": 0, "ty": "path"}},
                {"param": {"index": 0, "ty": "text", "default": result}},
            ):
                self.assertFalse(validator.is_valid(project(2, op)))

    def test_bit_set_runtime_only_values(self):
        validator = self.validators[2]
        doc = project(2, {"constant": {"dtype": "u32", "values": ["0", "2", "2"]}},
                      {"reshape": {"shape": ["3"]}}, {"bit_set": {"width": 4}})
        raw, positions, bits = doc["graph"]["nodes"]
        positions["inputs"] = [raw["id"]]
        bits["inputs"] = [positions["id"]]
        validator.validate(doc)
        result = {"width": 4, "bits": "0101"}
        for op in (
            {"constant": result}, {"constant": {"bit_set": result}},
            {"param": {"index": 0, "ty": {"bit_set": {"width": 4}}}},
            {"param": {"index": 0, "ty": "number", "default": result}},
        ):
            self.assertFalse(validator.is_valid(project(2, op)))

    def test_fixed_point_runtime_only_values(self):
        validator = self.validators[2]
        for width in (8, 16, 32, 64):
            for prefix in ("i", "u"):
                dtype = prefix + str(width)
                raw, decimal = ("-5", "-1.25") if prefix == "i" else ("255", "63.75")
                doc = project(2, {"constant": {"dtype": dtype, "value": raw}},
                              {"fixed_point": {"fraction_bits": 2}})
                doc["graph"]["nodes"][1]["inputs"] = ["0"]
                validator.validate(doc)
                spec = {"dtype": dtype, "fraction_bits": 2}
                result = dict(spec, raw=raw, decimal=decimal)
                for op in (
                    {"constant": result}, {"constant": {"fixed": result}},
                    {"param": {"index": 0, "ty": {"fixed": spec}}},
                    {"param": {"index": 0, "ty": "number", "default": result}},
                ):
                    self.assertFalse(validator.is_valid(project(2, op)))

    def test_complex_components_and_runtime_only_values(self):
        port = {"port": {"id": "imaginary"}}
        validator = self.validators[2]
        for real, imaginary in (("f32", "f32"), ("f32", "f64"), ("f64", "f32"), ("f64", "f64")):
            doc = project(2, {"constant": {"dtype": real, "value": "-0"}},
                          {"constant": {"dtype": imaginary, "value": "2.5"}},
                          "make_complex", "split_complex", port)
            a, b, make, split, imag = doc["graph"]["nodes"]
            make["inputs"] = [a["id"], b["id"]]
            split["inputs"] = [make["id"]]
            imag["inputs"] = [split["id"]]
            validator.validate(doc)
        for version, schema in self.validators.items():
            schema.validate(project(version, port))
            for dtype in ("f32", "f64", "f128"):
                value = {"dtype": dtype, "real": "3", "imaginary": "-4"}
                for op in (
                    {"constant": value}, {"constant": {"complex": value}},
                    {"param": {"index": 0, "ty": {"complex": dtype}}},
                    {"param": {"index": 0, "ty": "number", "default": value}},
                ):
                    with self.subTest(version=version, op=op):
                        self.assertFalse(schema.is_valid(project(version, op)))

    def test_rng_state_and_resume_port(self):
        validator = self.validators[2]
        state = {"method": "splitmix64", "version": 1, "state": "0"}
        doc = project(2, {"rng_state": state}, "random_uniform", {"port": {"id": "state"}}, "random_uniform")
        source, first, port, second = doc["graph"]["nodes"]
        first["inputs"] = [source["id"]]
        port["inputs"] = [first["id"]]
        second["inputs"] = [port["id"]]
        validator.validate(doc)
        self.assertFalse(self.validators[1].is_valid(project(1, {"rng_state": state})))
        source["inputs"] = []
        state["state"] = str(2**64 - 1)
        validator.validate(doc)
        source["inputs"] = ["src"]
        self.assertFalse(validator.is_valid(doc))
        for key in state:
            partial = state.copy()
            del partial[key]
            self.assertFalse(validator.is_valid(project(2, {"rng_state": partial})))
        for changes in (
            {"method": "SplitMix64"}, {"version": True}, {"version": "1"}, {"version": 2},
            {"extra": 0}, {"state": 0}, {"state": None}, {"state": "00"}, {"state": str(2**64)},
        ):
            self.assertFalse(validator.is_valid(project(2, {"rng_state": {**state, **changes}})))
        for op in (
            {"constant": state}, {"constant": {"rng_state": state}},
            {"param": {"index": 0, "ty": "rng_state"}},
            {"param": {"index": 0, "ty": {"rng_state": state}}},
            {"param": {"index": 0, "ty": "number", "default": state}},
        ):
            self.assertFalse(validator.is_valid(project(2, op)))

    def test_canonical_u64_boundaries(self):
        validator = Draft202012Validator(self.validators[2].schema["$defs"]["canonicalU64"])
        maximum = 2**64 - 1
        for n in range(21):
            step = 10**n
            boundary = maximum // step * step
            for i in (boundary - 1, boundary, boundary + 1, boundary + step):
                with self.subTest(state=i):
                    self.assertEqual(validator.is_valid(str(i)), 0 <= i <= maximum)
        for bad in ("", "01", "00", "+1", "-0", "1.0", "1e0", "２", " 2", "2\n"):
            self.assertFalse(validator.is_valid(bad))

    def test_graph_branches_require_selector_and_allow_common_arguments(self):
        other = {"id": "停止", "version": 2}
        for version, validator in self.validators.items():
            for op in (
                {"branch": {"when_true": REF, "when_false": other}},
                {"text_branch": {"arms": {"測定開始": REF, "": other}, "default": other}},
                {"text_branch": {"arms": {}, "default": REF}},
            ):
                doc = project(version, {"constant": True if "branch" in op else "測定開始"},
                              {"constant": 12}, op)
                node = doc["graph"]["nodes"][-1]
                self.assertFalse(validator.is_valid(doc))
                for inputs in ([], ["0"], ["0", "1", "1"]):
                    node["inputs"] = inputs
                    with self.subTest(version=version, op=op, inputs=inputs):
                        self.assertEqual(validator.is_valid(doc), version == 2 and bool(inputs))

    def test_graph_branches_reject_invalid_options_and_references(self):
        invalid = [
            "branch", "text_branch",
            {"branch": {"when_true": REF}},
            {"branch": {"when_false": REF}},
            {"branch": {"when_true": REF, "when_false": REF, "extra": 0}},
            {"text_branch": {"arms": {}}},
            {"text_branch": {"default": REF}},
            {"text_branch": {"arms": [], "default": REF}},
            {"text_branch": {"arms": {}, "default": REF, "extra": 0}},
        ]
        for bad in (None, "測定", {"id": "測定"}, {**REF, "version": -1}, {**REF, "extra": 0}):
            invalid.extend([
                {"branch": {"when_true": bad, "when_false": REF}},
                {"branch": {"when_true": REF, "when_false": bad}},
                {"text_branch": {"arms": {"測定開始": bad}, "default": REF}},
                {"text_branch": {"arms": {"測定開始": REF}, "default": bad}},
            ])
        for op in invalid:
            with self.subTest(op=op):
                doc = project(2, {"constant": True}, op)
                doc["graph"]["nodes"][-1]["inputs"] = ["0"]
                self.assertFalse(self.validators[2].is_valid(doc))

    def test_collect_options_and_arity(self):
        for version, validator in self.validators.items():
            for spec in ({"accept": "keep"}, {"accept": "採用", "value": "測定値"}):
                doc = project(version, {"for_loop": {"body": REF}}, {"collect": spec})
                node = doc["graph"]["nodes"][1]
                self.assertFalse(validator.is_valid(doc))
                for count in (0, 1, 2):
                    node["inputs"] = ["0"] * count
                    with self.subTest(version=version, spec=spec, count=count):
                        self.assertEqual(validator.is_valid(doc), version == 2 and count == 1)
            node["inputs"] = ["0"]
            for bad in ("collect", {"collect": None}, {"collect": {}},
                        {"collect": {"value": "sample"}}, {"collect": {"accept": "keep", "extra": 0}}):
                node["op"] = bad
                self.assertFalse(validator.is_valid(doc))
            for field in ("accept", "value"):
                for bad in (None, True, 0, [], {}):
                    node["op"] = {"collect": {"accept": "keep", field: bad}}
                    with self.subTest(version=version, field=field, invalid=bad):
                        self.assertFalse(validator.is_valid(doc))

    def test_for_loop_early_exit_and_iterations(self):
        for version, validator in self.validators.items():
            loop = {"for_loop": {"body": REF}}
            doc = project(version, loop)
            validator.validate(doc)
            for flag in (True, False):
                loop["for_loop"]["early_exit"] = flag
                self.assertEqual(validator.is_valid(doc), version == 2)
            for invalid in (None, 0, 1, "true", [], {}):
                loop["for_loop"]["early_exit"] = invalid
                self.assertFalse(validator.is_valid(doc))
            for invalid in ({"early_exit": True}, {"body": REF, "early_exit": True, "extra": 1}):
                self.assertFalse(validator.is_valid(project(version, {"for_loop": invalid})))
            for settings in ({}, {"early_exit": True}):
                doc = project(version, {"for_loop": {"body": REF, **settings}}, "iterations")
                doc["graph"]["nodes"][1]["inputs"] = ["0"]
                self.assertEqual(validator.is_valid(doc), version == 2)

    def test_array_trip_count_options_and_arity(self):
        for version, validator in self.validators.items():
            doc = project(version, {"array_trip_count": {}})
            node = doc["graph"]["nodes"][0]
            self.assertFalse(validator.is_valid(doc))
            for options in ({}, {"shortest": False}, {"shortest": True}):
                node["op"] = {"array_trip_count": options}
                for count in (0, 1, 2, 3, 32):
                    node["inputs"] = [str(i + 1) for i in range(count)]
                    with self.subTest(version=version, options=options, count=count):
                        self.assertEqual(validator.is_valid(doc), version == 2 and count >= 2)
            node["inputs"] = ["配列A", "配列B"]
            node["op"] = "array_trip_count"
            self.assertFalse(validator.is_valid(doc))
            for invalid in (None, False, [], {"shortest": True, "extra": False},
                            {"shortest": None}, {"shortest": 0}, {"shortest": 1}, {"shortest": "false"}):
                node["op"] = {"array_trip_count": invalid}
                self.assertFalse(validator.is_valid(doc))

    def test_tensor_stack_variable_arity(self):
        for version, validator in self.validators.items():
            for op, minimum in (("tensor_stack", 1), ("tensor_stack_padded", 2)):
                doc = project(version, op)
                node = doc["graph"]["nodes"][0]
                self.assertFalse(validator.is_valid(doc))
                for count in (0, 1, 2, 3, 4, 32):
                    node["inputs"] = [str(i + 1) for i in range(count)]
                    with self.subTest(version=version, op=op, count=count):
                        self.assertEqual(validator.is_valid(doc), version == 2 and count >= minimum)
                node["inputs"] = ["src"] * minimum
                for config in (None, {}, {"fill": 0}):
                    node["op"] = {op: config}
                    self.assertFalse(validator.is_valid(doc))

    def test_padded_stack_valid_port(self):
        port = {"port": {"id": "valid"}}
        for version, validator in self.validators.items():
            validator.validate(project(version, port))
            doc = project(version, {"constant": 0}, {"constant": 1}, {"constant": 2},
                          "tensor_stack", "tensor_stack", "tensor_stack_padded", port, "bool_all")
            zero, one, two, pair, single, stack, valid, check = doc["graph"]["nodes"]
            pair["inputs"] = [one["id"], two["id"]]
            single["inputs"] = [one["id"]]
            stack["inputs"] = [zero["id"], pair["id"], single["id"]]
            valid["inputs"] = [stack["id"]]
            check["inputs"] = [valid["id"]]
            self.assertEqual(validator.is_valid(doc), version == 2)

    def test_bool_tensor_source_and_mask_port(self):
        validator = self.validators[2]
        mask = {"shape": ["3"], "values": [True, False, True]}
        doc = project(2, {"bool_tensor": mask}, "tensor_mask", {"port": {"id": "indices"}})
        source, selected, indices = doc["graph"]["nodes"]
        selected["inputs"] = ["tensor", source["id"]]
        indices["inputs"] = [selected["id"]]
        validator.validate(doc)
        for spec in (mask, {"shape": ["0"], "values": []},
                     {"shape": ["2", "2"], "values": [True, True, True, False]}):
            doc = project(2, {"bool_tensor": spec})
            validator.validate(doc)
            self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
            source = doc["graph"]["nodes"][0]
            source["inputs"] = []
            validator.validate(doc)
            source["inputs"] = ["src"]
            self.assertFalse(validator.is_valid(doc))
        for invalid in (
            {}, {"shape": ["0"]}, {"values": []}, dict(mask, extra=True),
            dict(mask, shape=[]), dict(mask, shape=[3]), dict(mask, shape=["-1"]),
            dict(mask, values=True), dict(mask, values=[True, False, 1]),
            dict(mask, values=[True, False, "true"]), dict(mask, values=[True, False, None]),
        ):
            self.assertFalse(validator.is_valid(project(2, {"bool_tensor": invalid})))
        for op in (
            {"constant": mask}, {"constant": {"bool_tensor": mask}}, {"constant": mask["values"]},
            {"param": {"index": 0, "ty": "bool_tensor"}},
            {"param": {"index": 0, "ty": {"bool_tensor": {"rank": 1}}}},
            {"param": {"index": 0, "ty": {"tensor": {"dtype": "bool", "rank": 1}}}},
            {"param": {"index": 0, "ty": "bool", "default": mask}},
        ):
            self.assertFalse(validator.is_valid(project(2, op)))

    def test_tensor_parameter_and_runtime_only_values(self):
        validator = self.validators[2]
        tensor = {"dtype": "u8", "rank": 2}
        param = {"index": 0, "ty": {"tensor": tensor}}
        doc = project(2, {"param": param})
        validator.validate(doc)
        self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
        for invalid in (
            {}, {"dtype": "i8"}, {"rank": 2}, dict(tensor, extra=True), dict(tensor, dtype="text"),
            dict(tensor, rank=0), dict(tensor, rank="2"), dict(tensor, rank=2.5),
            dict(tensor, rank=True), dict(tensor, rank=2**64),
        ):
            param["ty"] = {"tensor": invalid}
            self.assertFalse(validator.is_valid(doc))
        param["ty"] = {"tensor": {"dtype": "f64", "rank": 1}}
        validator.validate(doc)
        runtime = {"dtype": "u8", "shape": ["1", "1"], "values": ["1"]}
        output = {"shape": ["1", "1"], "data": {"dtype": "u8", "values": ["1"]}}
        for value in (runtime, {"tensor": runtime}, output):
            self.assertFalse(validator.is_valid(project(2, {"constant": value})))
            self.assertFalse(validator.is_valid(project(2, {"param": dict(param, default=value)})))

    def test_enum_selection_and_case_are_v2_only(self):
        items = [
            {"id": 0, "name": "停止", "ja": "停止", "en": "Stop"},
            {"id": 2, "name": "計測中", "en": "Measuring"},
        ]
        select = {"definition": {"type_id": "mode", "items": items}, "selected": 2}
        case = {"type_id": "mode", "arms": {"0": 0, "2": 42}}
        doc = project(2, {"enum_select": select}, {"enum_case": case})
        source, branch = doc["graph"]["nodes"]
        branch["inputs"] = ["0"]
        validator = self.validators[2]
        validator.validate(doc)
        self.assertFalse(self.validators[1].is_valid(dict(doc, schema_version=1)))
        source["inputs"] = []
        items.reverse()
        items[0]["ja"] = "収録中"
        case["default"] = 0
        validator.validate(doc)
        source["inputs"] = ["1"]
        self.assertFalse(validator.is_valid(doc))
        source["inputs"] = []
        for inputs in ([], ["0", "0"]):
            branch["inputs"] = inputs
            self.assertFalse(validator.is_valid(doc))
        del branch["inputs"]
        self.assertFalse(validator.is_valid(doc))

    def test_enum_key_boundaries(self):
        validator = self.validators[2]
        case = {"type_id": "mode", "arms": {}}
        doc = project(2, {"enum_case": case})
        doc["graph"]["nodes"][0]["inputs"] = ["select"]
        # Probe every prefix boundary of the maximum ten-digit u32.
        maximum = 2**32 - 1
        for n in range(11):
            boundary = maximum // (10**n) * (10**n)
            for i in (boundary - 1, boundary, boundary + 1, boundary + 10**n):
                with self.subTest(key=i):
                    case["arms"] = {str(i): True}
                    self.assertEqual(validator.is_valid(doc), 0 <= i <= maximum)
        for key in ("", "02", "00", "+1", "-0", "1.0", "1e0", "２", " 2", "2\n"):
            with self.subTest(key=key):
                case["arms"] = {key: True}
                self.assertFalse(validator.is_valid(doc))

    def test_enum_shape_errors_and_runtime_only_values(self):
        validator = self.validators[2]
        item = {"id": 0, "name": "停止"}
        definition = {"type_id": "mode", "items": [item]}
        select = {"definition": definition, "selected": 0}
        runtime = {"type_id": "mode", "id": 0}
        for invalid in (
            {"definition": definition}, {"selected": 0}, dict(select, extra=True),
            dict(select, selected=-1), dict(select, selected=2**32),
            dict(select, definition={"items": [item]}),
            dict(select, definition=dict(definition, type_id=" ")),
            dict(select, definition=dict(definition, extra=1)),
        ):
            self.assertFalse(validator.is_valid(project(2, {"enum_select": invalid})))
        for invalid in (
            {"id": 0}, {"name": "停止"}, dict(item, id="0"), dict(item, id=2**32),
            dict(item, id=-1), dict(item, ja=0), dict(item, en=[]), dict(item, extra=0),
        ):
            definition["items"] = [invalid]
            self.assertFalse(validator.is_valid(project(2, {"enum_select": select})))
        case = {"type_id": "mode", "arms": {"0": 0}}
        for invalid in (
            {"type_id": "mode"}, {"arms": {}}, dict(case, extra=True),
            dict(case, default=runtime), dict(case, arms={"0": runtime}),
        ):
            doc = project(2, {"enum_case": invalid})
            doc["graph"]["nodes"][0]["inputs"] = ["select"]
            self.assertFalse(validator.is_valid(doc))
        for op in (
            {"constant": runtime},
            {"param": {"index": 0, "ty": "enum"}},
            {"param": {"index": 0, "ty": {"enum": "mode"}}},
            {"param": {"index": 0, "ty": "number", "default": runtime}},
        ):
            self.assertFalse(validator.is_valid(project(2, op)))

    def test_log_optional_base(self):
        for version, validator in self.validators.items():
            doc = project(version, "log")
            node = doc["graph"]["nodes"][0]
            self.assertFalse(validator.is_valid(doc))
            for count in range(4):
                node["inputs"] = ["x", "base", "extra"][:count]
                self.assertEqual(validator.is_valid(doc), version == 2 and count in (1, 2))
            node["inputs"] = ["x", None]
            self.assertFalse(validator.is_valid(doc))
            node["inputs"] = ["x"]
            for op in ({"log": {}}, {"log": {"base": 2}}):
                node["op"] = op
                self.assertFalse(validator.is_valid(doc))

    def test_div_rem_and_remainder_port(self):
        port = {"port": {"id": "remainder"}}
        for version, validator in self.validators.items():
            validator.validate(project(version, port))
            doc = project(version, {"div_rem": {}}, port)
            source, remainder = doc["graph"]["nodes"]
            remainder["inputs"] = [source["id"]]
            self.assertFalse(validator.is_valid(doc))
            for count in range(4):
                source["inputs"] = ["src"] * count
                self.assertEqual(validator.is_valid(doc), version == 2 and count == 2)
            source["inputs"] = ["a", "b"]
            for rounding in ("toward_zero", "floor"):
                source["op"] = {"div_rem": {"rounding": rounding}}
                self.assertEqual(validator.is_valid(doc), version == 2)
            source["op"] = "div_rem"
            self.assertFalse(validator.is_valid(doc))
            for invalid in (None, "floor", {"rounding": "floor", "extra": True}):
                source["op"] = {"div_rem": invalid}
                self.assertFalse(validator.is_valid(doc))
            for value in (None, 0, True, "Floor", "floor ", "nearest_even", "towardZero"):
                source["op"] = {"div_rem": {"rounding": value}}
                self.assertFalse(validator.is_valid(doc))

    def test_text_replace_count_port(self):
        port = {"port": {"id": "count"}}
        for version, validator in self.validators.items():
            validator.validate(project(version, port))
            doc = project(version, "text_replace", port)
            source, count = doc["graph"]["nodes"]
            source["inputs"] = ["text", "needle", "replacement"]
            count["inputs"] = [source["id"]]
            self.assertEqual(validator.is_valid(doc), version == 2)

    def test_required_choice_and_arity(self):
        for op, key, options, arity in (
            ("bit_shift", "direction", ["left", "right"], 2),
            ("bit_rotate", "direction", ["left", "right"], 2),
            ("timestamp", "epoch", ["unix1970", "legacy1904"], 2),
            ("split_timestamp", "epoch", ["unix1970", "legacy1904"], 1),
            ("path", "style", ["posix", "windows"], 1),
            ("text_case", "direction", ["upper", "lower"], 1),
            ("text_trim", "edge", ["start", "end", "both"], 1),
            ("inverse_trig", "function", ["asin", "acos", "atan"], 1),
        ):
            for version, validator in self.validators.items():
                doc = project(version, {op: {key: options[0]}})
                node = doc["graph"]["nodes"][0]
                self.assertFalse(validator.is_valid(doc))
                for count in range(4):
                    node["inputs"] = ["src"] * count
                    self.assertEqual(validator.is_valid(doc), version == 2 and count == arity)
                node["inputs"] = ["src"] * arity
                for option in options:
                    node["op"] = {op: {key: option}}
                    self.assertEqual(validator.is_valid(doc), version == 2)
                node["op"] = op
                self.assertFalse(validator.is_valid(doc))
                for bad in (None, {}, options[0], {key: options[0], "extra": 1}):
                    node["op"] = {op: bad}
                    self.assertFalse(validator.is_valid(doc))
                for value in (None, -1, True, options[0].title(), options[-1] + " ", "左", "", [options[-1]]):
                    node["op"] = {op: {key: value}}
                    self.assertFalse(validator.is_valid(doc))

    def test_in_range_options_and_arity(self):
        for version, validator in self.validators.items():
            doc = project(version, {"in_range": {}})
            node = doc["graph"]["nodes"][0]
            self.assertFalse(validator.is_valid(doc))
            for count in range(5):
                node["inputs"] = ["src"] * count
                self.assertEqual(validator.is_valid(doc), version == 2 and count == 3)
            node["inputs"] = ["value", "lower", "upper"]
            for lower in ({}, {"include_lower": False}, {"include_lower": True}):
                for upper in ({}, {"include_upper": False}, {"include_upper": True}):
                    node["op"] = {"in_range": {**lower, **upper}}
                    self.assertEqual(validator.is_valid(doc), version == 2)
            for invalid in ("in_range", {"in_range": None}, {"in_range": {"extra": True}}):
                node["op"] = invalid
                self.assertFalse(validator.is_valid(doc))
            for key in ("include_lower", "include_upper"):
                for invalid in (None, 0, 1, "true", []):
                    node["op"] = {"in_range": {key: invalid}}
                    self.assertFalse(validator.is_valid(doc))

    def test_v2_fixed_arity_operations(self):
        for op, arity in V2_FIXED_OPS.items():
            for version, validator in self.validators.items():
                doc = project(version, op)
                node = doc["graph"]["nodes"][0]
                self.assertFalse(validator.is_valid(doc))
                for count in range(5):
                    with self.subTest(version=version, op=op, count=count):
                        node["inputs"] = [str(i + 1) for i in range(count)]
                        self.assertEqual(validator.is_valid(doc), version == 2 and count == arity)
                for body in ({}, None):
                    node["inputs"] = ["src"] * arity
                    node["op"] = {op: body}
                    self.assertFalse(validator.is_valid(doc))
        for version, validator in self.validators.items():
            validator.validate(project(version, "length", "byte_length", "greater"))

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
