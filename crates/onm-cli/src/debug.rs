//! Line protocol shared by the native CLI and the offline editor worker.
use super::{LIMIT, Lang};
use onm_core::{Diagnostic, Project, Value, Vector};
use onm_engine::DebugEvent;
use serde_json::{Value as Json, json};
use std::io::{self, BufRead, Read, Write};

const MAX_INPUTS: usize = 64;
const ARRAY_PREVIEW: usize = 64;
const TEXT_PREVIEW: usize = 256;
const BIT_EDGE: usize = 32;

fn edges<T>(items: &[T], half: usize) -> impl Iterator<Item = &T> {
    let first = half.min(items.len());
    let last = first.max(items.len().saturating_sub(half));
    items[..first].iter().chain(&items[last..])
}

// One octet may occupy arbitrarily many zero-padded decimal digits.
// Also bound the single axis spelling, including that of an empty tensor.
fn octet_preview(value: &Value, kind: &str, values: &[String], axis_bytes: usize) -> Json {
    if values.len() <= ARRAY_PREVIEW
        && values
            .iter()
            .fold(axis_bytes, |n, s| n.saturating_add(s.len()))
            <= TEXT_PREVIEW
    {
        return json!(value);
    }
    let short: Vec<_> = edges(values, ARRAY_PREVIEW / 2)
        .map(|s| s.parse::<i128>().ok().and_then(|n| u8::try_from(n).ok()))
        .collect();
    json!({"kind":kind,"dtype":"u8","preview":short,"length":values.len()})
}

// Keep wide integer previews lossless for JavaScript by emitting decimal
// strings, including when the original tensor uses padded spellings.
fn integer_preview(value: &Value, kind: &str, v: &Vector, axis_bytes: usize) -> Json {
    let edges_per_side = if kind == "set" { 8 } else { ARRAY_PREVIEW / 2 };
    if v.values.len() <= 2 * edges_per_side
        && axis_bytes <= 20
        && v.values.iter().all(|s| s.len() <= 20)
    {
        return json!(value);
    }
    let short: Vec<_> = edges(&v.values, edges_per_side)
        .map(|s| s.parse::<i128>().ok().map(|n| n.to_string()))
        .collect();
    json!({"kind":kind,"dtype":v.dtype,"preview":short,"length":v.values.len()})
}

fn preview(value: &Value) -> Json {
    match value {
        // Use scalar boundaries rather than trusting the declared width or
        // assuming an in-memory bit string contains only ASCII.
        Value::BitSet { bits, .. } => match (
            bits.char_indices().nth(BIT_EDGE),
            bits.char_indices().nth_back(BIT_EDGE - 1),
        ) {
            (Some((end, _)), Some((start, _))) if end < start => json!({
                "kind": "bit_set", "preview": format!("{}…{}", &bits[..end], &bits[start..]),
                "length": BIT_EDGE * 2 + bits[end..start].chars().count(),
            }),
            _ => json!(value),
        },
        Value::Bytes { bytes } if bytes.len() > ARRAY_PREVIEW => {
            json!({"kind":"bytes", "preview":edges(bytes,ARRAY_PREVIEW/2).collect::<Vec<_>>(), "length":bytes.len()})
        }
        Value::Tensor(t) if t.shape.len() == 1 && t.data.dtype == onm_core::Kind::U8 => {
            octet_preview(value, "tensor", &t.data.values, t.shape[0].len())
        }
        Value::Vector(v) if v.dtype == onm_core::Kind::U8 => {
            octet_preview(value, "vector", &v.values, 0)
        }
        Value::Set { set } => integer_preview(value, "set", set, 0),
        Value::Tensor(t) if t.shape.len() == 1 && t.data.dtype.is_integer() => {
            integer_preview(value, "tensor", &t.data, t.shape[0].len())
        }
        Value::Vector(v) if v.dtype.is_integer() => integer_preview(value, "vector", v, 0),
        Value::BoolTensor { shape, values }
            if shape.len() == 1 && (values.len() > ARRAY_PREVIEW || shape[0].len() > 20) =>
        {
            json!({"kind":"tensor","dtype":"bool","preview":edges(values,ARRAY_PREVIEW/2).collect::<Vec<_>>(),"length":values.len()})
        }
        Value::Array(a) if a.len() > ARRAY_PREVIEW => {
            json!({"preview": &a[..ARRAY_PREVIEW], "length": a.len()})
        }
        Value::Text(s) | Value::Path { text: s, .. } => match s.char_indices().nth(TEXT_PREVIEW) {
            Some((end, _)) => {
                let mut short = json!({
                    "preview": &s[..end],
                    "length": TEXT_PREVIEW + s[end..].chars().count()
                });
                if let Value::Path {
                    style, absolute, ..
                } = value
                {
                    short["kind"] = json!("path");
                    short["style"] = json!(style);
                    short["absolute"] = json!(absolute);
                }
                short
            }
            None => json!(value),
        },
        _ => json!(value),
    }
}

fn message(event: &DebugEvent<'_>) -> Json {
    let mut msg = json!({
        "kind": if event.output.is_some() { "after" } else { "before" },
        "graph": event.graph,
        "id": event.node.id,
        "path": event.path,
        "depth": event.depth,
        "frame": event.frame,
        "level": event.level,
        "ns": event.elapsed.as_nanos(),
        "reserved": event.reserved,
    });
    if let Some(out) = event.output {
        msg["value"] = preview(out);
        msg["output_type"] = json!(out.ty());
    } else {
        if cfg!(target_os = "wasi") {
            msg["sources"] = json!(event.node.inputs);
        }
        msg["inputs"] = Json::Array(
            event
                .inputs
                .iter()
                .take(MAX_INPUTS)
                .map(|v| preview(v))
                .collect(),
        );
        if event.inputs.len() > MAX_INPUTS {
            msg["input_count"] = json!(event.inputs.len());
        }
    }
    msg
}

fn io_error(_: io::Error) -> Diagnostic {
    Diagnostic::new("IO", "")
}

// Keep the same buffered reader for the project and subsequent acknowledgements.
// A partial line at EOF is never a complete message, even when it ends in "go".
fn line(input: &mut impl BufRead, max: usize) -> Result<Vec<u8>, Diagnostic> {
    let mut bytes = Vec::new();
    input
        .by_ref()
        .take((max + 1) as u64)
        .read_until(b'\n', &mut bytes)
        .map_err(io_error)?;
    if bytes.last() != Some(&b'\n') {
        return Err(Diagnostic::new(
            if bytes.len() > max { "LIMIT" } else { "IO" },
            "",
        ));
    }
    bytes.pop();
    Ok(bytes)
}

fn send(out: &mut impl Write, message: &Json) -> Result<(), Diagnostic> {
    let mut bytes = serde_json::to_vec(message).map_err(|_| Diagnostic::new("JSON", ""))?;
    bytes.push(b'\n');
    out.write_all(&bytes)
        .and_then(|_| out.flush())
        .map_err(io_error)
}

pub(super) fn history(
    bytes: &[u8],
    path: &str,
) -> Result<Vec<onm_core::call_history::CallRecord>, Diagnostic> {
    let invalid = || Diagnostic::new("JSON", path);
    let raw = onm_core::parse_unique_json(bytes).map_err(|_| invalid())?;
    for item in raw.as_array().ok_or_else(invalid)? {
        if !(item["start"].is_object() || item["end"].is_object())
            || (item["end"].is_object() && !item["end"]["status"].is_string())
            || !(item["start"]["graph"].is_null() || item["start"]["graph"].is_object())
        {
            return Err(invalid());
        }
    }
    let events = serde_json::from_value(raw).map_err(|_| invalid())?;
    let records = onm_core::call_history::call_history(events)?;
    Ok(records)
}

pub(super) fn view_history(bytes: &[u8]) -> Result<(), Diagnostic> {
    use onm_core::call_history::CallLink;
    let link = |v| match v {
        CallLink::None => None,
        CallLink::Known(id) => Some(id.to_string()),
        CallLink::Missing(id) => Some(format!("?{id}")),
    };
    let mut data = String::from("{\"rows\":[");
    for (i, r) in history(bytes, "events")?.into_iter().enumerate() {
        if i > 0 {
            data.push(',');
        }
        data.push_str(&json!({"id":r.id.to_string(),"parent":link(r.parent),"origin":link(r.origin),"graph":r.graph,"status":r.status}).to_string());
        if data.len() > LIMIT - 2 {
            return Err(Diagnostic::new("LIMIT", "events"));
        }
    }
    data.push_str("]}");
    println!("{data}");
    Ok(())
}

fn exchange(input: &mut impl BufRead, out: &mut impl Write) -> Result<(), Diagnostic> {
    let project = Project::read(&line(input, LIMIT)?)?;
    let sink = std::cell::RefCell::new(&mut *out);
    let mut observe = |event: DebugEvent<'_>| {
        send(*sink.borrow_mut(), &message(&event))?;
        if event.output.is_none() && line(input, 2)? != b"go" {
            return Err(Diagnostic::new("ARGUMENT", event.path));
        }
        Ok(())
    };
    let report = if cfg!(target_os = "wasi") {
        let mut remaining = LIMIT;
        let mut truncated = false;
        let mut io_failure = None;
        let result = onm_engine::debug_project_with_calls(&project, &mut observe, &mut |event| {
            if truncated || io_failure.is_some() {
                return;
            }
            let limit_hit =
                matches!(event,onm_core::call_history::CallEvent::Start{id,..} if id>=10_000);
            let mut bytes = serde_json::to_vec(&json!({"kind":"call","event":event}))
                .expect("call messages are JSON");
            bytes.push(b'\n');
            if limit_hit || bytes.len() > remaining {
                truncated = true;
                io_failure = send(*sink.borrow_mut(), &json!({"kind":"truncated"})).err();
            } else {
                remaining -= bytes.len();
                let mut output = sink.borrow_mut();
                io_failure = output
                    .write_all(&bytes)
                    .and_then(|()| output.flush())
                    .err()
                    .map(io_error);
            }
        })?;
        if let Some(error) = io_failure {
            return Err(error);
        }
        result
    } else {
        onm_engine::debug_project(&project, &mut observe)?
    };
    if report.outputs.values().any(|v| match v {
        Value::Bytes { bytes } => !bytes.is_empty(),
        Value::Set { set } => !set.values.is_empty(),
        Value::BoolSet { bool_set } => !bool_set.is_empty(),
        _ => false,
    }) {
        crate::check_editor_outputs(report.outputs.values())?;
    }
    let trace: Vec<_> = report
        .trace
        .iter()
        .map(|m| json!({"id":m.id, "level":m.level, "ns":m.elapsed.as_nanos()}))
        .collect();
    send(
        out,
        &json!({
            "kind":"done", "outputs":report.outputs, "ns":report.elapsed.as_nanos(), "trace":trace
        }),
    )
}

pub(super) fn session(_lang: Lang) -> Result<(), Diagnostic> {
    exchange(&mut io::stdin().lock(), &mut io::stdout().lock())
}

#[cfg(not(target_os = "wasi"))]
pub(super) fn record_calls(
    project: &Project,
    destination: &str,
) -> Result<(), onm_engine::RunFailure> {
    super::timing::ensure_new(destination)?;
    let mut bytes = vec![b'['];
    let mut exceeded = false;
    let result = onm_engine::debug_project_with_calls(project, &mut |_| Ok(()), &mut |event| {
        if exceeded {
            return;
        }
        let encoded = serde_json::to_vec(&event).expect("call events serialize to JSON");
        if bytes.len() + encoded.len() + 2 > LIMIT {
            exceeded = true;
            return;
        }
        if bytes.len() > 1 {
            bytes.push(b',');
        }
        bytes.extend_from_slice(&encoded);
    });
    // Preserve an execution failure even if publishing the trace also fails.
    let save = if exceeded {
        Err(Diagnostic::new("LIMIT", destination))
    } else if bytes.len() > 1 {
        bytes.push(b']');
        super::write_new(destination, &bytes).map(|_| ())
    } else {
        Ok(())
    };
    match (result, save) {
        (Err(primary), Err(error)) => Err(onm_engine::RunFailure {
            primary,
            related: vec![error],
        }),
        (Err(error), _) | (_, Err(error)) => Err(error.into()),
        (Ok(report), Ok(())) => Ok(super::write_outputs(&report.outputs)?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(commands: &str) -> (Result<(), Diagnostic>, Vec<Json>) {
        let input = json!({"schema_version":1,"graph":{"nodes":[
            {"id":"in","op":{"constant":"測定\n開始"}},
            {"id":"out","op":"display","inputs":["in"]}
        ]}});
        let request = format!("{input}\n{commands}");
        let mut bytes = Vec::new();
        let status = exchange(&mut request.as_bytes(), &mut bytes);
        let events = bytes
            .as_slice()
            .lines()
            .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
            .collect();
        (status, events)
    }

    #[test]
    fn only_before_events_consume_commands() {
        let (result, events) = run("go\ngo\n");
        result.unwrap();
        assert_eq!(events.len(), 5);
        assert_eq!(events[0]["kind"], "before");
        assert!(events[0]["graph"].is_null());
        assert!(events[0].get("value").is_none());
        assert_eq!(events[1]["kind"], "after");
        assert!(events[1].get("inputs").is_none());
        assert_eq!(events[2]["inputs"], json!(["測定\n開始"]));
        assert_eq!(events[3]["value"], "測定\n開始");
        assert_eq!(events[4]["kind"], "done");
        assert_eq!(events[4]["outputs"]["out"], "測定\n開始");
        assert_eq!(events[4]["trace"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn disconnect_or_invalid_command_does_not_advance() {
        for commands in ["", "go", "no\n"] {
            let (result, events) = run(commands);
            assert!(result.is_err());
            assert_eq!(events.len(), 1);
            assert_eq!(events[0]["kind"], "before");
        }
        assert_eq!(line(&mut &b"xyz\n"[..], 2).unwrap_err().code, "LIMIT");
    }

    #[test]
    fn bit_set_previews_preserve_both_edges_and_count_actual_characters() {
        let prefix = "0".repeat(32);
        let suffix = "1".repeat(32);
        let full = Value::BitSet {
            width: 64,
            bits: format!("{prefix}{suffix}"),
        };
        assert_eq!(preview(&full), json!(full));
        for width in [65, 1_000_000] {
            let bits = format!("{prefix}{}{suffix}", "0".repeat(width as usize - 64));
            assert_eq!(
                preview(&Value::BitSet { width, bits }),
                json!({"kind":"bit_set","preview": format!("{prefix}…{suffix}"), "length": width})
            );
        }
        let malformed = Value::BitSet {
            width: 1,
            bits: "測".repeat(65),
        };
        let edge = "測".repeat(32);
        assert_eq!(
            preview(&malformed),
            json!({"kind":"bit_set","preview":format!("{edge}…{edge}"),"length":65})
        );
    }

    #[test]
    fn only_debug_steps_shorten_bit_sets() {
        let mut input: Json =
            serde_json::from_str(include_str!("../../../examples/bit_set.onm")).unwrap();
        input["graph"]["nodes"][2]["op"]["bit_set"]["width"] = json!(65);
        let request = format!("{input}\ngo\ngo\ngo\ngo\n");
        let mut bytes = Vec::new();
        exchange(&mut request.as_bytes(), &mut bytes).unwrap();
        let events: Vec<Json> = serde_json::Deserializer::from_slice(&bytes)
            .into_iter()
            .collect::<Result<_, _>>()
            .unwrap();
        let short = json!({"kind":"bit_set","preview":format!("{}…{}101", "0".repeat(32), "0".repeat(29)), "length":65});
        assert_eq!(events[5]["value"], short);
        assert_eq!(events[6]["inputs"][0], short);
        assert_eq!(events[7]["value"], short);
        assert_eq!(events[8]["kind"], "done");
        assert_eq!(
            events[8]["outputs"]["out"],
            json!({"width":65, "bits":format!("{}101", "0".repeat(62))})
        );
    }

    #[test]
    fn path_previews_keep_style_and_the_final_result_keeps_all_characters() {
        let prefix = format!("/../{}", "測😀".repeat(126));
        let full = Value::Path {
            text: prefix.clone(),
            style: onm_core::PathStyle::Posix,
            absolute: true,
        };
        assert_eq!(preview(&full), json!(full));

        let path = format!("{prefix}あ");
        let input = json!({"schema_version":2, "subgraphs":[], "layout":{}, "graph":{"nodes":[
            {"id":"in","op":{"constant":path}},
            {"id":"p","op":{"path":{"style":"posix"}},"inputs":["in"]},
            {"id":"out","op":"display","inputs":["p"]}
        ]}});
        let request = format!("{input}\ngo\ngo\ngo\n");
        let mut bytes = Vec::new();
        exchange(&mut request.as_bytes(), &mut bytes).unwrap();
        let events: Vec<Json> = serde_json::Deserializer::from_slice(&bytes)
            .into_iter()
            .collect::<Result<_, _>>()
            .unwrap();
        let short =
            json!({"kind":"path","style":"posix","absolute":true,"preview":prefix,"length":257});
        assert_eq!(events[3]["value"], short);
        assert_eq!(events[4]["inputs"][0], short);
        assert_eq!(events[5]["value"], short);
        assert_eq!(events[6]["kind"], "done");
        assert_eq!(
            events[6]["outputs"]["out"],
            json!({"style":"posix","absolute":true,"text":path})
        );
    }

    #[test]
    fn byte_preview_preserves_edges_and_short_values() {
        let short = Value::Bytes {
            bytes: vec![255; 64],
        };
        assert_eq!(preview(&short), json!({"bytes":vec![255;64]}));
        let bytes: Vec<u8> = (0..=255).collect();
        let tensor = Value::Tensor(onm_core::Tensor {
            shape: vec!["256".into()],
            data: onm_core::Vector {
                dtype: onm_core::Kind::U8,
                values: bytes.iter().map(u8::to_string).collect(),
            },
        });
        let expected: Vec<u8> = (0..32).chain(224..=255).collect();
        assert_eq!(
            preview(&Value::Bytes { bytes }),
            json!({"kind":"bytes","length":256,"preview":expected})
        );
        assert_eq!(
            preview(&tensor),
            json!({"kind":"tensor","dtype":"u8","length":256,"preview":expected})
        );
    }

    #[test]
    fn octet_previews_bound_decimal_padding_and_vector_length() {
        let vector = |values| onm_core::Vector {
            dtype: onm_core::Kind::U8,
            values,
        };
        let padded = vector(vec![format!("{}255", "0".repeat(4096)), "-0".into()]);
        let tensor = |shape: String, data| {
            Value::Tensor(onm_core::Tensor {
                shape: vec![shape],
                data,
            })
        };
        for (kind, value) in [
            ("vector", Value::Vector(padded.clone())),
            ("tensor", tensor("2".into(), padded)),
        ] {
            assert_eq!(
                preview(&value),
                json!({"kind":kind,"dtype":"u8","preview":[255,0],"length":2})
            );
        }
        let empty = tensor("0".repeat(4096), vector(vec![]));
        assert_eq!(
            preview(&empty),
            json!({"kind":"tensor","dtype":"u8","preview":[],"length":0})
        );
        let short = vector(vec!["002".into(); 64]);
        for v in [Value::Vector(short.clone()), tensor("64".into(), short)] {
            assert_eq!(preview(&v), json!(v));
        }
        let long = Value::Vector(vector((0..65).map(|x| x.to_string()).collect()));
        let expected: Vec<_> = (0..32).chain(33..65).collect();
        assert_eq!(
            preview(&long),
            json!({"kind":"vector","dtype":"u8","preview":expected,"length":65})
        );
    }

    #[test]
    fn set_preview_shortens_only_long_sets_and_preserves_u64_digits() {
        let set = |n: u64| Value::Set {
            set: Vector {
                dtype: onm_core::Kind::U64,
                values: (0..n).rev().map(|i| (u64::MAX - i).to_string()).collect(),
            },
        };
        assert_eq!(preview(&set(16)), json!(set(16)));
        let short = preview(&set(17));
        assert_eq!(short["kind"], "set");
        assert_eq!(short["length"], 17);
        assert_eq!(short["preview"].as_array().unwrap().len(), 16);
        assert_eq!(short["preview"][7], (u64::MAX - 9).to_string());
        assert_eq!(short["preview"][8], (u64::MAX - 7).to_string());
        assert_eq!(short["preview"][15], u64::MAX.to_string());
        let booleans = Value::BoolSet {
            bool_set: vec![false, true],
        };
        assert_eq!(preview(&booleans), json!(booleans));
        let mask = Value::BoolTensor {
            shape: vec!["65".into()],
            values: vec![true; 65],
        };
        assert_eq!(
            preview(&mask),
            json!({"kind":"tensor","dtype":"bool","preview":vec![true;64],"length":65})
        );
    }

    #[test]
    fn previews_use_scalar_and_element_counts() {
        let prefix = "測😀".repeat(128);
        assert_eq!(preview(&Value::Text(prefix.clone())), prefix);
        assert_eq!(
            preview(&Value::Text(format!("{prefix}あ"))),
            json!({"preview":prefix, "length":257})
        );
        assert_eq!(
            preview(&Value::Array(vec![1.; 65])),
            json!({"preview":vec![1.;64], "length":65})
        );
    }
}
