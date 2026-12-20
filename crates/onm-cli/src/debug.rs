//! Line protocol shared by the native CLI and the offline editor worker.
use super::{LIMIT, Lang};
use onm_core::{Diagnostic, Project, Value};
use onm_engine::DebugEvent;
use serde_json::{Value as Json, json};
use std::io::{self, BufRead, Read, Write};

const MAX_INPUTS: usize = 64;
const ARRAY_PREVIEW: usize = 64;
const TEXT_PREVIEW: usize = 256;

fn preview(value: &Value) -> Json {
    match value {
        Value::Array(a) if a.len() > ARRAY_PREVIEW => {
            json!({"preview": &a[..ARRAY_PREVIEW], "length": a.len()})
        }
        Value::Text(s) => match s.char_indices().nth(TEXT_PREVIEW) {
            Some((end, _)) => json!({
                "preview": &s[..end],
                "length": TEXT_PREVIEW + s[end..].chars().count()
            }),
            None => json!(s),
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
    } else {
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

fn exchange(input: &mut impl BufRead, out: &mut impl Write) -> Result<(), Diagnostic> {
    let project = Project::read(&line(input, LIMIT)?)?;
    let report = onm_engine::debug_project(&project, &mut |event| {
        send(out, &message(&event))?;
        if event.output.is_none() && line(input, 2)? != b"go" {
            return Err(Diagnostic::new("ARGUMENT", event.path));
        }
        Ok(())
    })?;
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
