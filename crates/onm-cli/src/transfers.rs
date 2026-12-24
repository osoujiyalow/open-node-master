//! Replay prepares a schedule and counts without loading or executing a graph.
use super::LIMIT;
use onm_core::{
    Diagnostic,
    transfer::{TransferTrace, replay},
};

fn prepare(
    bytes: &[u8],
    speed: &str,
) -> Result<(TransferTrace, onm_core::transfer::Replay), Diagnostic> {
    let bad = || Diagnostic::new("JSON", "events");
    let raw = onm_core::parse_unique_json(bytes).map_err(|_| bad())?;
    if !raw.is_object()
        || !raw["events"].as_array().is_some_and(|events| {
            events
                .iter()
                .all(|e| e.get("graph").is_some_and(|g| g.is_null() || g.is_object()))
        })
    {
        return Err(bad());
    }
    let trace: TransferTrace = serde_json::from_value(raw).map_err(|_| bad())?;
    let speed = speed
        .parse()
        .map_err(|_| Diagnostic::new("ARGUMENT", "speed"))?;
    let result = replay(&trace, speed)?;
    Ok((trace, result))
}

#[cfg(not(target_os = "wasi"))]
pub(super) fn schedule(bytes: &[u8], speed: &str) -> Result<(), Diagnostic> {
    let (_, result) = prepare(bytes, speed)?;
    emit(&result)
}

pub(super) fn view(bytes: &[u8], speed: &str) -> Result<(), Diagnostic> {
    #[derive(serde::Serialize)]
    struct Step {
        edge: usize,
        frame: String,
        at_ns: String,
    }
    #[derive(serde::Serialize)]
    struct View {
        run_id: String,
        incomplete: bool,
        counts: Vec<onm_core::transfer::EdgeCount>,
        events: Vec<Step>,
    }
    let (trace, result) = prepare(bytes, speed)?;
    let mut events = Vec::with_capacity(trace.events.len());
    // Counts are sorted by graph, producer, consumer and input slot. Share
    // that table with the browser and keep 64-bit integers out of JS Number.
    for (event, time) in trace.events.iter().zip(result.at_ns) {
        let edge = result
            .counts
            .binary_search_by(|c| {
                (&c.graph, &c.source, &c.target, c.index).cmp(&(
                    &event.graph,
                    &event.source,
                    &event.target,
                    event.index,
                ))
            })
            .map_err(|_| Diagnostic::new("JSON", "events"))?;
        events.push(Step {
            edge,
            frame: event.frame.to_string(),
            at_ns: time.to_string(),
        });
    }
    emit(&View {
        run_id: result.run_id,
        incomplete: result.incomplete,
        counts: result.counts,
        events,
    })
}

fn emit(result: &impl serde::Serialize) -> Result<(), Diagnostic> {
    let json = serde_json::to_string(result).map_err(|_| Diagnostic::new("JSON", "events"))?;
    if json.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", "events"));
    }
    println!("{json}");
    Ok(())
}

/// Record observed inputs only. Stop appending at the first missing transfer,
/// but let the debugger finish execution and report the original result.
#[cfg(not(target_os = "wasi"))]
pub(super) fn record(
    project: &onm_core::Project,
    run_id: &str,
    destination: &str,
) -> Result<(), onm_engine::RunFailure> {
    use onm_core::transfer::Transfer;
    use std::time::Instant;

    if run_id.trim().is_empty() {
        return Err(Diagnostic::new("ARGUMENT", "run_id").into());
    }
    super::timing::ensure_new(destination)?;
    // Reserve the longer suffix before execution, including JSON escaping in
    // the run ID. Never split a UTF-8 scalar or publish a partial JSON event.
    const COMPLETE: &[u8] = br#"],"incomplete":false}"#;
    const PARTIAL: &[u8] = br#"],"incomplete":true}"#;
    let mut bytes = br#"{"run_id":"#.to_vec();
    serde_json::to_writer(&mut bytes, run_id).expect("run IDs serialize to JSON");
    bytes.extend_from_slice(br#","events":["#);
    let header = bytes.len();
    if header + COMPLETE.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", "run_id").into());
    }

    let mut started = false;
    let mut incomplete = false;
    let clock = Instant::now();
    let result = onm_engine::debug_project(project, &mut |event| {
        if event.output.is_some() || incomplete {
            return Ok(());
        }
        started = true;
        let Ok(at_ns) = u64::try_from(clock.elapsed().as_nanos()) else {
            incomplete = true;
            return Ok(());
        };
        // All pins observed at this step share one timestamp. The debugger's
        // actual argument slice excludes order links and omitted defaults.
        for (index, (source, _)) in event.node.inputs.iter().zip(event.inputs).enumerate() {
            let transfer = Transfer {
                at_ns,
                graph: event.graph.cloned(),
                source: source.clone(),
                target: event.node.id.clone(),
                index,
                frame: event.frame as u64,
            };
            let before = bytes.len();
            if before != header {
                bytes.push(b',');
            }
            serde_json::to_writer(&mut bytes, &transfer).expect("transfers serialize to JSON");
            if bytes.len() + COMPLETE.len() > LIMIT {
                bytes.truncate(before);
                incomplete = true;
                break;
            }
        }
        Ok(())
    });
    // Failed validation produces no observations; a successful empty graph
    // still has a complete, empty trace.
    if let (false, Err(error)) = (started, &result) {
        return Err(error.clone().into());
    }
    bytes.extend_from_slice(if incomplete || result.is_err() {
        PARTIAL
    } else {
        COMPLETE
    });
    match (result, super::write_new(destination, &bytes)) {
        (Err(primary), Err(error)) => Err(onm_engine::RunFailure {
            primary,
            related: vec![error],
        }),
        (Err(error), _) | (_, Err(error)) => Err(error.into()),
        (Ok(report), Ok(_)) => Ok(super::write_outputs(&report.outputs)?),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn missing_graph_cannot_be_assumed_main() {
        let input = br#"{"run_id":"a","incomplete":false,"events":[{"at_ns":0,"source":"x","target":"y","index":0,"frame":0}]}"#;
        assert_eq!(super::schedule(input, "1").unwrap_err().code, "JSON");
    }
}
