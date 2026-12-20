//! Pure, level-synchronous dataflow execution.
#![forbid(unsafe_code)]
mod eval;

use onm_core::{Diagnostic, Graph, Op, Value, validate};
use std::{
    collections::BTreeMap,
    thread,
    time::{Duration, Instant},
};

pub const MAX_JOBS: usize = 64;
const TEXT_BUDGET: usize = 64 * 1024 * 1024;

#[derive(Debug)]
pub struct Measurement {
    pub id: String,
    pub level: usize,
    pub elapsed: Duration,
}
#[derive(Debug)]
pub struct Report {
    pub outputs: BTreeMap<String, Value>,
    pub trace: Vec<Measurement>,
    pub elapsed: Duration,
}

type Step = Result<(Value, Duration), Diagnostic>;

/// Verify the whole graph before executing. No partial output is published on error.
pub fn run(graph: &Graph, jobs: usize) -> Result<Report, Diagnostic> {
    if !(1..=MAX_JOBS).contains(&jobs) {
        return Err(Diagnostic::new("JOBS", ""));
    }
    let plan = validate(graph)?;
    let start = Instant::now();
    let mut values = BTreeMap::<&str, Value>::new();
    let mut trace = Vec::with_capacity(graph.nodes.len());
    let mut budget = TEXT_BUDGET;
    for (level, indices) in plan.levels.iter().enumerate() {
        // Bound string fan-out before starting workers, independently of their count.
        let mut tasks = Vec::with_capacity(indices.len());
        for &index in indices {
            let node = &graph.nodes[index];
            let args: Vec<_> = node.inputs.iter().map(|id| &values[id.as_str()]).collect();
            let size = |v: &Value| if let Value::Text(s) = v { s.len() } else { 0 };
            let bytes = match (&node.op, args.as_slice()) {
                (Op::Constant(v), _) => size(v),
                (Op::Case { arms, default }, [Value::Text(key)]) => {
                    size(arms.get(key).unwrap_or(default))
                }
                (Op::Concat, _) | (Op::Display, _) => args.iter().map(|v| size(v)).sum(),
                _ => 0,
            };
            budget = budget
                .checked_sub(bytes)
                .ok_or_else(|| Diagnostic::new("LIMIT", &node.id))?;
            tasks.push((node, args));
        }
        let mut results: Vec<Step> = Vec::with_capacity(tasks.len());
        let execute = |&(node, ref args): &(&onm_core::Node, Vec<&Value>)| {
            let t = Instant::now();
            eval::eval(node, args).map(|v| (v, t.elapsed()))
        };
        if jobs == 1 || tasks.len() < 2 {
            results.extend(tasks.iter().map(execute));
        } else {
            thread::scope(|scope| -> Result<(), Diagnostic> {
                let mut handles = Vec::new();
                for chunk in tasks.chunks(tasks.len().div_ceil(jobs)) {
                    let handle = thread::Builder::new()
                        .spawn_scoped(scope, move || chunk.iter().map(execute).collect::<Vec<_>>())
                        .map_err(|_| Diagnostic::new("WORKER", &chunk[0].0.id))?;
                    handles.push(handle);
                }
                for handle in handles {
                    results.extend(handle.join().map_err(|_| Diagnostic::new("WORKER", ""))?);
                }
                Ok(())
            })?;
        }
        // Commit by stable ID, never by worker completion order.
        for (&index, result) in indices.iter().zip(results) {
            let id = &graph.nodes[index].id;
            let (value, elapsed) = result?;
            values.insert(id, value);
            trace.push(Measurement {
                id: id.clone(),
                level,
                elapsed,
            });
        }
    }
    let outputs = graph
        .nodes
        .iter()
        .filter(|n| matches!(n.op, Op::Display))
        .map(|n| {
            (
                n.id.clone(),
                values.remove(n.id.as_str()).expect("validated display"),
            )
        })
        .collect();
    Ok(Report {
        outputs,
        trace,
        elapsed: start.elapsed(),
    })
}
