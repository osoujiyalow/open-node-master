//! Versioned project documents. Reading and migration do not execute or require
//! complete wiring, so an unfinished editor document can also be migrated.
use crate::{Diagnostic, Graph, Node, Subgraph};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, MapAccess, SeqAccess, Visitor},
    ser::SerializeStruct,
};
use serde_json::Value as Json;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub schema_version: u32,
    pub graph: Graph,
    pub subgraphs: Vec<Subgraph>,
    pub layout: BTreeMap<String, Json>,
}

pub(crate) fn check_version(version: u32) -> Result<(), Diagnostic> {
    match version {
        1 | 2 => Ok(()),
        _ => Err(Diagnostic::new("VERSION", "/schema_version")),
    }
}

impl Serialize for Project {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let include = self.schema_version != 1 || !self.subgraphs.is_empty();
        let mut doc = serializer.serialize_struct("Project", if include { 4 } else { 3 })?;
        doc.serialize_field("schema_version", &self.schema_version)?;
        doc.serialize_field("graph", &self.graph)?;
        if include {
            doc.serialize_field("subgraphs", &self.subgraphs)?;
        }
        doc.serialize_field("layout", &self.layout)?;
        doc.end()
    }
}

impl<'de> Deserialize<'de> for Project {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let doc = UniqueJson::deserialize(d)?;
        Self::decode(doc.0).map_err(|e| de::Error::custom(format!("{} {}", e.code, e.node)))
    }
}

fn json_error(path: &str) -> Diagnostic {
    Diagnostic::new("JSON", path)
}

fn location(e: serde_json::Error) -> Diagnostic {
    json_error(&format!("line {} column {}", e.line(), e.column()))
}

// Serde also accepts positional structs and {"add":null} for unit variants.
// These encodings are ambiguous in an editor and outside both published schemas.
fn value_shape(value: &Json) -> bool {
    match value {
        Json::Array(a) => a.iter().all(Json::is_number),
        Json::Object(_) => value["dtype"].is_string(),
        _ => true,
    }
}
// No supported integer can carry 64 fractional bits. The actual raw
// integer width is checked later, once the input is connected.
const MAX_FRACTION_BITS: u8 = 63;

fn operation_shape(op: &Json) -> bool {
    let Some(fields) = op.as_object() else {
        return op.is_string();
    };
    fields.iter().all(|(tag, arg)| match tag.as_str() {
        "constant" => value_shape(arg),
        "collect" => {
            arg.is_object()
                && arg["accept"].is_string()
                && arg.get("value").is_none_or(Json::is_string)
        }
        "array_trip_count" => arg.is_object() && arg.get("shortest").is_none_or(Json::is_boolean),
        "in_range" | "bool_tensor" | "rng_state" | "bit_set" => arg.is_object(),
        "path" => arg.is_object() && arg["style"].is_string(),
        "timestamp" | "split_timestamp" => arg.is_object() && arg["epoch"].is_string(),
        "fixed_point" => {
            arg.is_object()
                && arg["fraction_bits"]
                    .as_u64()
                    .is_some_and(|f| f <= u64::from(MAX_FRACTION_BITS))
        }
        "reshape" | "nd_index" | "tensor_fill" | "tensor_replace" | "tensor_reverse"
        | "tensor_slice" | "tensor_insert" | "tensor_concat" | "tensor_rotate" => arg.is_object(),
        "tensor_sort" => arg.is_object() && arg["order"].is_string(),
        "tensor_delete" | "tensor_channels" => arg.is_object(),
        "text_trim" => arg.is_object() && arg["edge"].is_string(),
        "tensor_split" | "bit_shift" | "bit_rotate" | "text_case" => {
            arg.is_object() && arg["direction"].is_string()
        }
        "inverse_trig" => arg.is_object() && arg["function"].is_string(),
        "div_rem" => arg.is_object() && arg.get("rounding").is_none_or(Json::is_string),
        "cast" => {
            arg.is_object()
                && arg["dtype"].is_string()
                && arg.get("rounding").is_none_or(Json::is_string)
        }
        "enum_select" => {
            arg.is_object()
                && arg["definition"].is_object()
                && arg["definition"]["items"]
                    .as_array()
                    .is_some_and(|items| items.iter().all(Json::is_object))
        }
        "case" | "enum_case" => {
            arg.is_object()
                && value_shape(&arg["default"])
                && arg["arms"]
                    .as_object()
                    .is_some_and(|a| a.values().all(value_shape))
        }
        "periodic" => arg.is_object() && arg["mode"].is_string(),
        "pipeline" => arg.is_object(),
        "timing_tap" | "stream_tap" => arg.is_object() && arg["field"].is_string(),
        "acquire" => arg.is_object() && arg["plan"].is_object(),
        "param" => {
            arg.is_object()
                && (arg["ty"].is_string()
                    || arg["ty"].as_object().is_some_and(|o| {
                        o.len() == 1
                            && (o.get("scalar").is_some_and(|t| t.is_string() && t != "f64")
                                || o.get("vector").is_some_and(Json::is_string)
                                || o.get("tensor")
                                    .is_some_and(|t| t.is_object() && t["dtype"].is_string()))
                    }))
                && value_shape(&arg["default"])
        }
        "branch" => {
            arg.is_object() && arg["when_true"].is_object() && arg["when_false"].is_object()
        }
        "text_branch" => {
            arg.is_object()
                && arg["default"].is_object()
                && arg["arms"]
                    .as_object()
                    .is_some_and(|a| a.values().all(Json::is_object))
        }
        "call" | "port" => arg.is_object(),
        "for_loop" => arg["body"].is_object() && arg.get("early_exit").is_none_or(Json::is_boolean),
        "while_loop" => arg["body"].is_object(),
        "sequence" => {
            arg["steps"]
                .as_array()
                .is_some_and(|steps| steps.iter().all(Json::is_object))
                && (arg["cleanup"].is_null() || arg["cleanup"].is_object())
        }
        _ => false,
    })
}

// Diagnose unsupported precision at the node before serde rejects the raw
// literal or parameter. Never interpret arbitrary labels or layout as types.
fn extended_complex(op: &Json) -> bool {
    fn extended(value: &Json) -> bool {
        matches!(value.as_str(), Some("extended" | "ext" | "f80" | "f128"))
    }
    fn complex(value: &Json) -> bool {
        extended(value) || extended(&value["dtype"]) || extended(&value["precision"])
    }
    fn literal(value: &Json) -> bool {
        complex(&value["complex"])
            || (value.get("real").is_some() && value.get("imaginary").is_some() && complex(value))
    }
    if complex(&op["make_complex"])
        || literal(&op["constant"])
        || complex(&op["param"]["ty"]["complex"])
        || literal(&op["param"]["default"])
    {
        return true;
    }
    ["case", "enum_case"].iter().any(|tag| {
        let cases = &op[*tag];
        literal(&cases["default"])
            || cases["arms"]
                .as_object()
                .is_some_and(|arms| arms.values().any(literal))
    })
}

fn check_graph_shape(graph: &Json, path: &str, version: u32) -> Result<(), Diagnostic> {
    if !graph.is_object() {
        return Err(json_error(path));
    }
    let Some(nodes) = graph["nodes"].as_array() else {
        return Err(json_error(&format!("{path}/nodes")));
    };
    for (i, node) in nodes.iter().enumerate() {
        let op = &node["op"];
        // Once decoded, explicit false and an omitted v1 field look identical.
        if version == 1 && op["for_loop"].get("early_exit").is_some() {
            return Err(Diagnostic::new(
                "VERSION",
                node["id"].as_str().unwrap_or(path),
            ));
        }
        if op.is_object() && extended_complex(op) {
            return Err(Diagnostic::new(
                "UNSUPPORTED_TYPE",
                &format!("{path}/nodes/{i}"),
            ));
        }
        if !node.is_object() || !operation_shape(op) {
            return Err(json_error(&format!("{path}/nodes/{i}")));
        }
    }
    Ok(())
}

// Locate a bad node only on failure. Keep JSON values out of diagnostics.
fn graph_error(graph: &Json, path: &str) -> Diagnostic {
    if let Some(nodes) = graph["nodes"].as_array() {
        if let Some(i) = nodes.iter().position(|n| Node::deserialize(n).is_err()) {
            return json_error(&format!("{path}/nodes/{i}"));
        }
    }
    json_error(path)
}

// Apply the same version rules to decoded and programmatically edited graphs.
pub(crate) fn check_operations(
    schema_version: u32,
    graph: &Graph,
    subgraphs: &[Subgraph],
) -> Result<(), Diagnostic> {
    if schema_version == 1
        && std::iter::once(graph)
            .chain(subgraphs.iter().map(|s| &s.graph))
            .any(|g| {
                g.nodes
                    .iter()
                    .any(|n| matches!(n.op, crate::Op::Acquire { .. }))
            })
    {
        return Err(Diagnostic::new("VERSION", "acquire"));
    }
    if schema_version == 1 {
        use crate::{Op, Type, Value};
        let typed = |v: &Value| {
            matches!(
                v,
                Value::Typed(_)
                    | Value::Vector(_)
                    | Value::Tensor(_)
                    | Value::IndexOption { .. }
                    | Value::RngState { .. }
                    | Value::Complex { .. }
                    | Value::Fixed { .. }
                    | Value::BitSet { .. }
                    | Value::Path { .. }
                    | Value::Timestamp { .. }
                    | Value::Bytes { .. }
                    | Value::Set { .. }
                    | Value::BoolSet { .. }
                    | Value::BoolTensor { .. }
            )
        };
        for n in std::iter::once(graph)
            .chain(subgraphs.iter().map(|s| &s.graph))
            .flat_map(|g| &g.nodes)
        {
            if match &n.op {
                Op::DivRem { .. }
                | Op::Negate
                | Op::Absolute
                | Op::Reciprocal
                | Op::Power
                | Op::Sqrt
                | Op::Log
                | Op::Exp
                | Op::Sin
                | Op::Cos
                | Op::Tan
                | Op::InverseTrig { .. }
                | Op::RoundEven
                | Op::Ceil
                | Op::Floor
                | Op::FixedPoint { .. }
                | Op::BitSet { .. }
                | Op::Path { .. }
                | Op::Timestamp { .. }
                | Op::SplitTimestamp { .. }
                | Op::MakeComplex
                | Op::SplitComplex
                | Op::RandomUniform
                | Op::RngState { .. }
                | Op::BoolTensor { .. }
                | Op::ForLoop {
                    early_exit: true, ..
                }
                | Op::Collect { .. }
                | Op::Iterations
                | Op::ArrayTripCount { .. }
                | Op::MakeSet
                | Op::SetCount
                | Op::SetContains
                | Op::BoolAll
                | Op::TensorMask
                | Op::TensorStack
                | Op::TensorStackPadded
                | Op::TensorFill { .. }
                | Op::TensorReplace { .. }
                | Op::TensorReverse { .. }
                | Op::TensorSlice { .. }
                | Op::TensorInsert { .. }
                | Op::TensorConcat { .. }
                | Op::TensorSort { .. }
                | Op::TensorRotate { .. }
                | Op::TensorUnique
                | Op::TensorDelete { .. }
                | Op::TensorSplit { .. }
                | Op::TensorStride
                | Op::TensorChannels { .. }
                | Op::TensorExtrema
                | Op::TensorFind
                | Op::TextFind
                | Op::TextReplace
                | Op::TextCase { .. }
                | Op::TextTrim { .. }
                | Op::TensorShape
                | Op::TensorCount
                | Op::Transpose
                | Op::Reshape { .. }
                | Op::NdIndex { .. }
                | Op::Equal
                | Op::NotEqual
                | Op::Less
                | Op::GreaterEqual
                | Op::LessEqual
                | Op::InRange { .. }
                | Op::Clamp
                | Op::Select
                | Op::BoolAnd
                | Op::BoolOr
                | Op::BoolXor
                | Op::BoolNot
                | Op::BitAnd
                | Op::BitXor
                | Op::BitNot
                | Op::BitShift { .. }
                | Op::BitRotate { .. }
                | Op::BitExtract
                | Op::ToBytes
                | Op::FromBytes
                | Op::Utf8Encode
                | Op::Utf8Decode
                | Op::TextSlice
                | Op::ByteSlice
                | Op::ScalarCount
                | Op::Utf8Size
                | Op::Branch { .. }
                | Op::TextBranch { .. }
                | Op::EnumCase { .. }
                | Op::EnumSelect { .. }
                | Op::Periodic(_)
                | Op::TimingTap { .. }
                | Op::Cast { .. }
                | Op::Pipeline(_)
                | Op::StreamTap { .. } => true,
                Op::Constant(v) => typed(v),
                Op::Param { ty, default, .. } => {
                    matches!(
                        ty,
                        Type::Scalar(_)
                            | Type::Vector(_)
                            | Type::Tensor { .. }
                            | Type::IndexOption
                            | Type::RngState
                            | Type::Complex(_)
                            | Type::Fixed { .. }
                            | Type::BitSet { .. }
                            | Type::Path
                            | Type::Timestamp
                            | Type::Bytes
                            | Type::Set(_)
                            | Type::BoolSet
                            | Type::BoolTensor { .. }
                    ) || default.as_ref().is_some_and(typed)
                }
                Op::Case { arms, default } => typed(default) || arms.values().any(typed),
                _ => false,
            } {
                return Err(Diagnostic::new("VERSION", &n.id));
            }
        }
    }
    Ok(())
}

impl Project {
    pub fn read(bytes: &[u8]) -> Result<Self, Diagnostic> {
        let text = std::str::from_utf8(bytes)
            .map_err(|e| Diagnostic::new("UTF8", &format!("byte {}", e.valid_up_to())))?;
        // Skip future schema fields rather than interpreting them as today's graph.
        #[derive(Deserialize)]
        struct Header {
            schema_version: u32,
        }
        let header: Header = serde_json::from_str(text).map_err(|e| {
            if e.is_data() {
                json_error("/schema_version")
            } else {
                location(e)
            }
        })?;
        check_version(header.schema_version)?;
        Self::decode(parse_unique_json(bytes).map_err(location)?)
    }

    fn decode(doc: Json) -> Result<Self, Diagnostic> {
        let Json::Object(mut fields) = doc else {
            return Err(json_error("/"));
        };
        let schema_version = u32::deserialize(fields.remove("schema_version").unwrap_or_default())
            .map_err(|_| json_error("/schema_version"))?;
        check_version(schema_version)?;
        let raw = fields.remove("graph").ok_or_else(|| json_error("/graph"))?;
        check_graph_shape(&raw, "/graph", schema_version)?;
        let graph = Graph::deserialize(&raw).map_err(|_| graph_error(&raw, "/graph"))?;
        drop(raw);
        let subgraphs = match fields.remove("subgraphs") {
            Some(Json::Array(items)) => items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    let path = format!("/subgraphs/{i}");
                    if !item.is_object() {
                        return Err(json_error(&path));
                    }
                    check_graph_shape(&item["graph"], &format!("{path}/graph"), schema_version)?;
                    Subgraph::deserialize(&item).map_err(|_| {
                        if Graph::deserialize(&item["graph"]).is_err() {
                            graph_error(&item["graph"], &format!("{path}/graph"))
                        } else {
                            json_error(&path)
                        }
                    })
                })
                .collect::<Result<_, _>>()?,
            None if schema_version == 1 => vec![],
            _ => return Err(json_error("/subgraphs")),
        };
        check_operations(schema_version, &graph, &subgraphs)?;
        let layout = match fields.remove("layout") {
            Some(Json::Object(map)) => map.into_iter().collect(),
            None if schema_version == 1 => BTreeMap::new(),
            _ => return Err(json_error("/layout")),
        };
        if let Some(key) = fields.keys().next() {
            return Err(json_error(&format!(
                "/{}",
                key.replace('~', "~0").replace('/', "~1")
            )));
        }
        Ok(Self {
            schema_version,
            graph,
            subgraphs,
            layout,
        })
    }

    /// Write deterministic UTF-8 JSON with a final LF. Only definition lists
    /// are reordered. Inputs, exports, sequence steps and layout arrays keep order.
    pub fn to_v2_bytes(&self) -> Result<Vec<u8>, Diagnostic> {
        self.to_v2_bytes_with_limit(usize::MAX)
    }

    /// Prefer the usual pretty representation, falling back to compact JSON
    /// only when indentation would put the document over the transport limit.
    /// The final LF counts toward the limit in either representation.
    pub fn to_v2_bytes_with_limit(&self, limit: usize) -> Result<Vec<u8>, Diagnostic> {
        check_version(self.schema_version)?;
        let mut doc = self.clone();
        doc.schema_version = 2;
        doc.subgraphs
            .sort_by(|a, b| (&a.id, a.version).cmp(&(&b.id, b.version)));
        for graph in
            std::iter::once(&mut doc.graph).chain(doc.subgraphs.iter_mut().map(|d| &mut d.graph))
        {
            graph.nodes.sort_by(|a, b| a.id.cmp(&b.id));
            // Reject an invalid programmatic edit before the round-trip guard
            // below could misreport its decoding failure as NON_FINITE.
            for node in &graph.nodes {
                if matches!(node.op, crate::Op::FixedPoint { fraction_bits } if fraction_bits > MAX_FRACTION_BITS)
                {
                    return Err(Diagnostic::new("FIXED_BITS", &node.id));
                }
            }
        }
        let mut bytes = serde_json::to_vec_pretty(&doc).map_err(|_| json_error("/"))?;
        if bytes.len() >= limit {
            bytes.clear();
            serde_json::to_writer(&mut bytes, &doc).map_err(|_| json_error("/"))?;
            if bytes.len() >= limit {
                return Err(Diagnostic::new("LIMIT", ""));
            }
        }
        bytes.push(b'\n');
        // serde_json maps non-finite floats to null, including optional defaults.
        // Never publish bytes that change or discard the original values.
        if Self::read(&bytes).as_ref() != Ok(&doc) {
            return Err(Diagnostic::new("NON_FINITE", "/"));
        }
        Ok(bytes)
    }
}

// serde_json::Value normally discards earlier object entries with the same key.
// Check keys after escape decoding, including inside arbitrary layout arrays.
struct UniqueJson(Json);

impl<'de> Deserialize<'de> for UniqueJson {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Checked;
        impl<'de> Visitor<'de> for Checked {
            type Value = Json;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON with unique object keys")
            }
            fn visit_unit<E>(self) -> Result<Json, E> {
                Ok(Json::Null)
            }
            fn visit_bool<E>(self, v: bool) -> Result<Json, E> {
                Ok(v.into())
            }
            fn visit_str<E>(self, v: &str) -> Result<Json, E> {
                Ok(v.into())
            }
            fn visit_f64<E>(self, v: f64) -> Result<Json, E> {
                Ok(v.into())
            }
            fn visit_i64<E>(self, v: i64) -> Result<Json, E> {
                Ok(v.into())
            }
            fn visit_u64<E>(self, v: u64) -> Result<Json, E> {
                Ok(v.into())
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
                let mut items = vec![];
                while let Some(UniqueJson(value)) = seq.next_element()? {
                    items.push(value);
                }
                Ok(Json::Array(items))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
                let mut fields = serde_json::Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if fields.contains_key(&key) {
                        return Err(de::Error::custom("duplicate key"));
                    }
                    let UniqueJson(value) = map.next_value()?;
                    fields.insert(key, value);
                }
                Ok(Json::Object(fields))
            }
        }
        d.deserialize_any(Checked).map(UniqueJson)
    }
}

// A duplicate key must not silently redirect execution to the last case.
pub(crate) fn unique_map<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<BTreeMap<String, T>, D::Error> {
    struct Unique<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Unique<T> {
        type Value = BTreeMap<String, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("unique keys")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut values = BTreeMap::new();
            while let Some((key, value)) = map.next_entry()? {
                if values.insert(key, value).is_some() {
                    return Err(de::Error::custom("duplicate key"));
                }
            }
            Ok(values)
        }
    }
    d.deserialize_map(Unique(std::marker::PhantomData))
}

/// Reject duplicate object keys, including in nested protocol arguments.
pub fn parse_unique_json(bytes: &[u8]) -> serde_json::Result<Json> {
    serde_json::from_slice::<UniqueJson>(bytes).map(|v| v.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_case_after_unescaping_is_invalid() {
        let json = r#"{"schema_version":1,"graph":{"nodes":[{"id":"A","op":{"case":{"arms":{"あ":1,"\u3042":2},"default":0}}}]}}"#;
        assert_eq!(Project::read(json.as_bytes()).unwrap_err().code, "JSON");
    }
    #[test]
    fn roundtrip_keeps_ids_and_unmodified_unicode() {
        let json = r#"{"schema_version":1,"layout":{"A":{"x":1}},"graph":{"nodes":[{"id":"A","label":"計測 Test","op":{"constant":"か\u3099"}}]}}"#;
        let p = Project::read(json.as_bytes()).unwrap();
        let bytes = serde_json::to_vec(&p).unwrap();
        assert!(std::str::from_utf8(&bytes).unwrap().contains("か\u{3099}"));
        assert_eq!(Project::read(&bytes).unwrap(), p);
    }

    #[test]
    fn minimal_v1_migrates_without_mutating_source() {
        let p = Project::read(br#"{"schema_version":1,"graph":{"nodes":[]}}"#).unwrap();
        assert_eq!(p.schema_version, 1);
        assert!(p.layout.is_empty() && p.subgraphs.is_empty());
        crate::validate_project(&p).unwrap();
        let bytes = p.to_v2_bytes().unwrap();
        assert_eq!(bytes, b"{\n  \"schema_version\": 2,\n  \"graph\": {\n    \"nodes\": []\n  },\n  \"subgraphs\": [],\n  \"layout\": {}\n}\n");
        let q = Project::read(&bytes).unwrap();
        crate::validate_project(&q).unwrap();
        assert_eq!(q.schema_version, 2);
        assert_eq!(p.schema_version, 1);
        assert_eq!(q.to_v2_bytes().unwrap(), bytes);
        let serialized = serde_json::to_vec(&q).unwrap();
        assert_eq!(serde_json::from_slice::<Project>(&serialized).unwrap(), q);
    }

    #[test]
    fn fixed_point_fraction_bits_follow_the_document_and_input_limits() {
        let mut doc = serde_json::json!({
            "schema_version": 2, "subgraphs": [], "layout": {},
            "graph": {"nodes": [
                {"id": "a", "op": {"constant": {"dtype": "u8", "value": "1"}}},
                {"id": "b", "op": {"fixed_point": {"fraction_bits": 0}}, "inputs": ["a"]}
            ]}
        });
        for bits in [0, 7, 8, 63] {
            doc["graph"]["nodes"][1]["op"]["fixed_point"]["fraction_bits"] = Json::from(bits);
            let project = Project::read(&serde_json::to_vec(&doc).unwrap()).unwrap();
            let bytes = project.to_v2_bytes().unwrap();
            assert_eq!(Project::read(&bytes).unwrap(), project);
            if bits < 8 {
                crate::validate_project(&project).unwrap();
            } else {
                assert_eq!(
                    crate::validate_project(&project).unwrap_err().code,
                    "FIXED_BITS"
                );
            }
        }
        let mut project = Project::read(&serde_json::to_vec(&doc).unwrap()).unwrap();
        for fraction_bits in [64, 255] {
            project.graph.nodes[1].op = crate::Op::FixedPoint { fraction_bits };
            let issue = Project::read(&serde_json::to_vec(&project).unwrap()).unwrap_err();
            assert_eq!(
                (issue.code, issue.node.as_str()),
                ("JSON", "/graph/nodes/1")
            );
            assert_eq!(project.to_v2_bytes().unwrap_err().code, "FIXED_BITS");
        }
    }

    #[test]
    fn strict_v2_and_structural_locations() {
        for (text, path) in [
            (
                r#"{"schema_version":2,"graph":{"nodes":[]},"layout":{}}"#,
                "/subgraphs",
            ),
            (
                r#"{"schema_version":2,"graph":{"nodes":[]},"subgraphs":[]}"#,
                "/layout",
            ),
            (
                r#"{"schema_version":2,"graph":{"nodes":[]},"subgraphs":[],"layout":null}"#,
                "/layout",
            ),
            (
                r#"{"schema_version":1,"graph":{"nodes":1}}"#,
                "/graph/nodes",
            ),
            (
                r#"{"schema_version":1,"graph":{"nodes":[{"id":"A","op":"unknown"}]}}"#,
                "/graph/nodes/0",
            ),
            (
                r#"{"schema_version":1,"graph":{"nodes":[]},"subgraphs":[{"graph":{}}]}"#,
                "/subgraphs/0/graph/nodes",
            ),
            (
                r#"{"schema_version":1,"graph":{"nodes":[]},"x/y~":false}"#,
                "/x~1y~0",
            ),
        ] {
            assert_eq!(
                Project::read(text.as_bytes()).unwrap_err(),
                json_error(path)
            );
            assert!(serde_json::from_str::<Project>(text).is_err());
        }
    }

    #[test]
    fn reject_non_schema_serde_encodings() {
        for op in [
            serde_json::json!({"add":null}),
            serde_json::json!({"call":["x",1]}),
            serde_json::json!({"sequence":{"steps":[["x",1]]}}),
            serde_json::json!({"while_loop":{"body":["a",1],"max_iterations":3}}),
            serde_json::json!({"param":{"ty":{"number":null},"index":0}}),
        ] {
            let doc = serde_json::json!({"schema_version":2,"graph":{"nodes":[{"id":"x","op":op}]},"subgraphs":[],"layout":{}});
            assert_eq!(
                Project::read(doc.to_string().as_bytes()).unwrap_err(),
                json_error("/graph/nodes/0")
            );
        }
    }

    #[test]
    fn byte_syntax_and_version_errors() {
        let mut bytes = "日本".as_bytes().to_vec();
        bytes.push(255);
        assert_eq!(
            Project::read(&bytes).unwrap_err(),
            Diagnostic::new("UTF8", "byte 6")
        );
        assert_eq!(
            Project::read(br#"{"graph":null,"schema_version":7}"#).unwrap_err(),
            Diagnostic::new("VERSION", "/schema_version")
        );
        let e = Project::read(b"{\n ?").unwrap_err();
        assert_eq!(e.code, "JSON");
        assert!(e.node.starts_with("line 2 column "));
    }

    #[test]
    fn duplicate_keys_are_rejected_at_all_depths() {
        for text in [
            r#"{"schema_version":1,"graph":{"nodes":[]},"layout":{"x":[{"a":1,"\u0061":2}]}}"#,
            r#"{"schema_version":1,"graph":{"nodes":[]},"graph":{"nodes":[]}}"#,
            r#"{"schema_version":1,"graph":{"nodes":[]},"schema_version":2}"#,
        ] {
            assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
            assert!(serde_json::from_str::<Project>(text).is_err());
        }
    }

    #[test]
    fn canonicalizes_definitions_only_and_preserves_floats_and_drafts() {
        let p = Project::read(br#"{
          "schema_version":1,
          "graph":{"nodes":[
            {"id":"z","op":"subtract","inputs":["z","a"],"after":["q","b"]},
            {"id":"a","op":{"constant":[0.8455124082255701,-0.0,5e-324,1.2345678901234567]}},
            {"id":"b","op":{"sequence":{"steps":[{"id":"beta","version":1},{"id":"alpha","version":2}]}}}
          ]},
          "layout":{"z":{"y":2,"x":[3,2,1]}},
          "subgraphs":[
            {"id":"beta","version":1,"output":"z","exports":["z","a"],"graph":{"nodes":[{"id":"z","op":"display"},{"id":"a","op":"display"}]}},
            {"id":"alpha","version":2,"output":"x","graph":{"nodes":[]}},
            {"id":"alpha","version":1,"output":"y","graph":{"nodes":[]}}
          ]
        }"#).unwrap();
        assert!(crate::validate_project(&p).is_err());
        let bytes = p.to_v2_bytes().unwrap();
        let q = Project::read(&bytes).unwrap();
        assert_eq!(q.graph.nodes[2], p.graph.nodes[0]);
        assert_eq!(q.graph.nodes[1], p.graph.nodes[2]);
        assert_eq!(q.layout, p.layout);
        assert_eq!(q.subgraphs[0], p.subgraphs[2]);
        assert_eq!(q.subgraphs[1], p.subgraphs[1]);
        assert_eq!(q.subgraphs[2].exports, ["z", "a"]);
        assert_eq!(q.subgraphs[2].graph.nodes[0].id, "a");
        let crate::Op::Constant(crate::Value::Array(numbers)) = &q.graph.nodes[0].op else {
            panic!("expected array")
        };
        for (n, expected) in
            numbers
                .iter()
                .zip([0.8455124082255701_f64, -0.0, 5e-324, 1.2345678901234567])
        {
            assert_eq!(n.to_bits(), expected.to_bits());
        }
        assert_eq!(q.to_v2_bytes().unwrap(), bytes);
    }

    #[test]
    fn non_finite_defaults_do_not_disappear_during_migration() {
        let mut p =
            Project::read(br#"{"schema_version":1,"graph":{"nodes":[{"id":"p","op":"display"}]}}"#)
                .unwrap();
        p.graph.nodes[0].op = crate::Op::Param {
            index: 0,
            ty: crate::Type::Number,
            default: Some(crate::Value::Number(f64::NAN)),
        };
        assert_eq!(p.to_v2_bytes().unwrap_err().code, "NON_FINITE");
    }
}
