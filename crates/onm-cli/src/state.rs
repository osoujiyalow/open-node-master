//! One explicit, run-local state session per command. Only the selected
//! transition runs. No project writes, plugins or device acquisition.
use super::{LIMIT, read_limited};
use onm_core::{Diagnostic, GraphRef, Project, Value, validate_project};
use onm_engine::{events::EventBus, state::StateSession};
use serde::Deserialize;
use std::io::Read;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    project: String,
    plan: Plan,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    graph: GraphRef,
    instance: String,
    initial: Value,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    op: String,
    #[serde(default)]
    args: Vec<Value>,
}

fn execute(project: Project, plan: Plan, jobs: usize) -> Result<String, Diagnostic> {
    let Plan {
        graph,
        instance,
        initial,
        steps,
    } = plan;
    if steps.is_empty() || steps.len() > 256 {
        return Err(Diagnostic::new("STATE_STEPS", &instance));
    }
    validate_project(&project)?;
    let mut session = StateSession::new(&project.subgraphs, jobs)?;
    let mut events = EventBus::default();
    events.define(&instance, initial.ty())?;
    events.subscribe(&instance, "trace")?;
    session.define(&graph, &instance, initial, 0)?;
    let mut previous = session.invoke(&graph, &instance, "read", &[])?;
    let mut output = String::from("[");
    for (index, step) in steps.into_iter().enumerate() {
        let next = session
            .invoke(&graph, &instance, &step.op, &step.args)
            .map_err(|mut e| {
                e.node = format!("steps[{index}]/{}", e.node);
                e
            })?;
        let mut event = None;
        if previous.version != next.version {
            events.change(
                &instance,
                (*previous.value).clone(),
                (*next.value).clone(),
                |_, delivery| event = Some(delivery.id),
            )?;
        }
        #[derive(serde::Serialize)]
        struct Row<'a> {
            op: &'a str,
            version: u64,
            value: &'a Value,
            event: Option<u64>,
        }
        let row = serde_json::to_string(&Row {
            op: &step.op,
            version: next.version,
            value: &next.value,
            event,
        })
        .map_err(|_| Diagnostic::new("JSON", &instance))?;
        if output.len() + row.len() + 2 > LIMIT {
            return Err(Diagnostic::new("LIMIT", &instance));
        }
        if index > 0 {
            output.push(',');
        }
        output.push_str(&row);
        previous = next;
    }
    output.push(']');
    Ok(output)
}

fn decode<T: serde::de::DeserializeOwned>(input: impl Read, name: &str) -> Result<T, Diagnostic> {
    let data = read_limited(input, name)?;
    let text = std::str::from_utf8(&data).map_err(|_| Diagnostic::new("UTF8", name))?;
    serde_json::from_str(text).map_err(|_| Diagnostic::new("JSON", name))
}

pub fn worker(input: impl Read) -> Result<String, Diagnostic> {
    let request: Request = decode(input, "stdin")?;
    execute(Project::read(request.project.as_bytes())?, request.plan, 1)
}

#[cfg(not(target_os = "wasi"))]
pub fn files(path: &str, steps: &str, jobs: usize) -> Result<String, Diagnostic> {
    let input = std::fs::File::open(steps).map_err(|_| Diagnostic::new("IO", steps))?;
    execute(super::read_project(path)?, decode(input, steps)?, jobs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value as Json, json};
    const EXAMPLE: &str = include_str!("../../../examples/state/accumulator.onm");
    fn sample() -> Json {
        json!({"project":EXAMPLE,"plan":serde_json::from_str::<Json>(include_str!("../../../examples/state/steps.json")).unwrap()})
    }
    #[test]
    fn version_and_change_are_distinct() {
        let request = sample().to_string();
        let result = worker(request.as_bytes()).unwrap();
        let rows: Vec<Json> = serde_json::from_str(&result).unwrap();
        assert_eq!(rows.len(), 7);
        for (i, (value, version, changed)) in [
            (10., 1, true),
            (12., 2, true),
            (13., 3, true),
            (13., 4, false),
            (13., 4, false),
            (0., 5, true),
            (0., 5, false),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(rows[i]["value"], value);
            assert_eq!(rows[i]["version"], version);
            assert_eq!(rows[i]["event"].is_number(), changed);
        }
        assert_eq!(worker(request.as_bytes()).unwrap(), result);
    }
    #[test]
    fn failed_step_has_index_and_does_not_return_partial_output() {
        let mut request = sample();
        request["plan"]["steps"][1]["args"] = json!(["不正"]);
        let err = worker(request.to_string().as_bytes()).unwrap_err();
        assert_eq!(err.code, "TYPE");
        assert_eq!(err.node, "steps[1]/delta");
        request["plan"]["steps"] = json!([]);
        assert_eq!(
            worker(request.to_string().as_bytes()).unwrap_err().code,
            "STATE_STEPS"
        );
    }
}
