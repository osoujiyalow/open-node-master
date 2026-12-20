//! Pure, level-synchronous dataflow execution.
#![forbid(unsafe_code)]
mod eval;
mod regions;

use onm_core::{
    Diagnostic, Graph, GraphRef, Node, Op, Plan, Program, Project, Subgraph, Value, plan_all,
    validate_project,
};
use std::{
    collections::BTreeMap,
    thread,
    time::{Duration, Instant},
};

pub const MAX_JOBS: usize = 64;
const BYTE_BUDGET: usize = 64 * 1024 * 1024;
const NODE_BUDGET: usize = 1_000_000;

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
type Values<'a> = BTreeMap<&'a str, Value>;
type Task<'a> = (&'a Node, Vec<&'a Value>);

/// Retain the Phase 2 API for graphs without a definition library.
pub fn run(graph: &Graph, jobs: usize) -> Result<Report, Diagnostic> {
    execute(graph, &[], plan_all(graph, &[])?, jobs)
}

pub fn run_project(project: &Project, jobs: usize) -> Result<Report, Diagnostic> {
    execute(
        &project.graph,
        &project.subgraphs,
        validate_project(project)?,
        jobs,
    )
}

struct Runtime<'a> {
    bodies: BTreeMap<GraphRef, (&'a Subgraph, &'a Plan)>,
    trace: Vec<Measurement>,
    bytes: usize,
    jobs: usize,
}

fn execute(
    graph: &Graph,
    defs: &[Subgraph],
    program: Program,
    jobs: usize,
) -> Result<Report, Diagnostic> {
    if !(1..=MAX_JOBS).contains(&jobs) {
        return Err(Diagnostic::new("JOBS", ""));
    }
    let start = Instant::now();
    let bodies = defs
        .iter()
        .map(|d| {
            let k = d.key();
            let plan = &program.bodies[&k];
            (k, (d, plan))
        })
        .collect();
    let mut rt = Runtime {
        bodies,
        trace: Vec::new(),
        bytes: BYTE_BUDGET,
        jobs,
    };
    let mut values = rt.frame(graph, &program.main, &[], "")?;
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
        trace: rt.trace,
        elapsed: start.elapsed(),
    })
}

fn size(value: &Value) -> usize {
    match value {
        Value::Text(s) => s.len(),
        Value::Array(a) => a.len() * 8,
        _ => 0,
    }
}

// Reserve dynamic result storage before parallel fan-out.
fn allocation(node: &Node, args: &[&Value]) -> usize {
    match (&node.op, args) {
        (Op::Constant(v), _) => size(v),
        (Op::Case { arms, default }, [Value::Text(key)]) => size(arms.get(key).unwrap_or(default)),
        (Op::Concat | Op::Display, _) => args.iter().map(|v| size(v)).sum(),
        (Op::Append, [array, _]) => size(array) + 8,
        (Op::Array, _) => args.len() * 8,
        _ => 0,
    }
}
fn leaf((node, args): &Task<'_>) -> Step {
    let t = Instant::now();
    eval::eval(node, args).map(|v| (v, t.elapsed()))
}
fn parallel(tasks: &[Task<'_>], jobs: usize) -> Result<Vec<Step>, Diagnostic> {
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in tasks.chunks(tasks.len().div_ceil(jobs)) {
            let h = thread::Builder::new()
                .spawn_scoped(scope, move || chunk.iter().map(leaf).collect::<Vec<_>>())
                .map_err(|_| Diagnostic::new("WORKER", &chunk[0].0.id))?;
            handles.push(h);
        }
        let mut results = Vec::with_capacity(tasks.len());
        for handle in handles {
            results.extend(handle.join().map_err(|_| Diagnostic::new("WORKER", ""))?);
        }
        Ok(results)
    })
}

impl Runtime<'_> {
    fn reserve(&mut self, bytes: usize, id: &str) -> Result<(), Diagnostic> {
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or_else(|| Diagnostic::new("LIMIT", id))?;
        Ok(())
    }

    // Each invocation owns its node values and history. Nested calls reuse the
    // validated plan, never the preceding invocation's locals or thread pool.
    fn frame<'g>(
        &mut self,
        graph: &'g Graph,
        plan: &Plan,
        params: &[&Value],
        prefix: &str,
    ) -> Result<Values<'g>, Diagnostic> {
        let mut values = Values::new();
        let mut ports = BTreeMap::new();
        let mut histories: BTreeMap<&str, Vec<f64>> = graph
            .nodes
            .iter()
            .filter(|n| matches!(n.op, Op::History))
            .map(|n| (n.inputs[0].as_str(), Vec::new()))
            .collect();
        for (level, indices) in plan.levels.iter().enumerate() {
            let mut tasks = Vec::with_capacity(indices.len());
            let mut pure = true;
            for &index in indices {
                let node = &graph.nodes[index];
                let args: Vec<_> = node.inputs.iter().map(|id| &values[id.as_str()]).collect();
                pure &= !matches!(
                    node.op,
                    Op::Port { .. }
                        | Op::Call(_)
                        | Op::Sequence { .. }
                        | Op::WhileLoop { .. }
                        | Op::ForLoop { .. }
                        | Op::History
                        | Op::Param { .. }
                );
                self.reserve(
                    allocation(node, &args) + prefix.len() + node.id.len(),
                    &node.id,
                )?;
                tasks.push((node, args));
            }
            let mut results = Vec::with_capacity(tasks.len());
            if pure && self.jobs > 1 && tasks.len() > 1 && prefix.is_empty() {
                results = parallel(&tasks, self.jobs)?;
            } else {
                for (node, args) in &tasks {
                    let t = Instant::now();
                    let id = format!("{prefix}{}", node.id);
                    let copy = |rt: &mut Self, v: &Value| {
                        rt.reserve(size(v), &id)?;
                        Ok(v.clone())
                    };
                    let result = match &node.op {
                        Op::Param { index, default, .. } => {
                            let value = params
                                .get(*index)
                                .copied()
                                .or(default.as_ref())
                                .ok_or_else(|| Diagnostic::new("ARITY", &id))?;
                            copy(self, value)
                        }
                        Op::Call(key) => {
                            let called = self.call(key, args, &id)?;
                            ports.insert(node.id.as_str(), called.exports);
                            Ok(called.output)
                        }
                        Op::Port { id: port } => copy(self, &ports[node.inputs[0].as_str()][port]),
                        Op::Sequence { steps, cleanup } => {
                            self.sequence(steps, cleanup.as_ref(), args[0], &id)
                        }
                        Op::WhileLoop {
                            body,
                            max_iterations,
                        } => self.repeat(body, args, *max_iterations, true, None, &id),
                        Op::ForLoop { body } => {
                            let Value::Number(n) = args[0] else {
                                unreachable!()
                            };
                            if !(0.0..=100_000.0).contains(n) || n.fract() != 0.0 {
                                return Err(Diagnostic::new("COUNT", &id));
                            }
                            self.repeat(
                                body,
                                &args[1..],
                                *n as u32,
                                false,
                                histories.get_mut(node.id.as_str()),
                                &id,
                            )
                        }
                        Op::History => {
                            let a = &histories[node.inputs[0].as_str()];
                            self.reserve(a.len() * 8, &id)?;
                            Ok(Value::Array(a.clone()))
                        }
                        _ => eval::eval(node, args).map_err(|e| Diagnostic::new(e.code, &id)),
                    }?;
                    results.push(Ok((result, t.elapsed())));
                }
            }
            for (&index, result) in indices.iter().zip(results) {
                let id = &graph.nodes[index].id;
                let (value, elapsed) = result?;
                if self.trace.len() >= NODE_BUDGET {
                    return Err(Diagnostic::new("LIMIT", id));
                }
                values.insert(id, value);
                self.trace.push(Measurement {
                    id: format!("{prefix}{id}"),
                    level,
                    elapsed,
                });
            }
        }
        Ok(values)
    }
}
