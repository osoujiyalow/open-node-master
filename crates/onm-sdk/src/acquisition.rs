//! Preflight all main-graph virtual sources, then advance one common clock.
//! Publish the arrays atomically only after every acquisition succeeds.
use crate::daq::{Plan, Task};
use onm_core::{Diagnostic, Op, Project, Value, validate_project};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, Diagnostic>;
struct Group {
    plan: Plan,
    task: Task,
    sent: usize,
    bindings: Vec<(usize, usize)>,
}
#[derive(Serialize, Debug)]
pub struct Frame<'a> {
    pub task: usize,
    pub name: &'a str,
    pub channels: &'a [String],
    pub unit: &'a str,
    pub hz: u32,
    pub offset: usize,
    pub ms: u32,
    pub status: &'a str,
    pub rows: &'a [Vec<f64>],
    pub times_ms: Vec<f64>,
}
pub struct Batch(Vec<Group>);
impl Batch {
    pub fn prepare(p: &Project) -> Result<Self> {
        validate_project(p)?;
        let mut names = BTreeMap::new();
        let mut ports = BTreeSet::new();
        let mut groups: Vec<Group> = vec![];
        for (i, n) in p.graph.nodes.iter().enumerate() {
            let Op::Acquire { plan, channel } = &n.op else {
                continue;
            };
            let error = || Diagnostic::new("DAQ", &n.id);
            if p.schema_version != 2 {
                return Err(error());
            }
            let spec: Plan = serde_json::from_value(plan.clone()).map_err(|_| error())?;
            spec.validate()?;
            if *channel >= spec.channels.len()
                || spec.name.len() > 128
                || spec.name.chars().any(char::is_control)
            {
                return Err(error());
            }
            let k = *names.entry(spec.name.clone()).or_insert(groups.len());
            if k == groups.len() {
                if spec.channels.iter().any(|s| !ports.insert(s.clone())) {
                    return Err(Diagnostic::new("CONFLICT", &n.id));
                }
                groups.push(Group {
                    task: Task::new(spec.clone())?,
                    plan: spec,
                    sent: 0,
                    bindings: vec![],
                });
            } else if serde_json::to_vec(&groups[k].plan).ok() != serde_json::to_vec(&spec).ok() {
                return Err(Diagnostic::new("CONFLICT", &n.id));
            }
            if groups[k].bindings.iter().any(|&(_, c)| c == *channel) {
                return Err(error());
            }
            groups[k].bindings.push((i, *channel));
        }
        Ok(Self(groups))
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn tick(&mut self, emit: &mut impl FnMut(Frame<'_>) -> Result<()>) -> Result<()> {
        for g in &mut self.0 {
            g.task.start()?
        }
        // The clock has 1 ms resolution. The 25 ms reporting cadence must not
        // allow earlier groups to publish samples beyond a peer's failure.
        let mut active: Vec<_> = (0..self.0.len()).collect();
        for ms in 1..=60000 {
            let mut pending = false;
            let mut failure: Option<usize> = None;
            for &idx in &active {
                let task = &mut self.0[idx].task;
                if task.record().status != "pending" {
                    continue;
                }
                match task.advance_to(ms)? {
                    "pending" => pending = true,
                    "complete" | "window_end" => {}
                    // Simultaneous failures are ordered by unique task name.
                    _ => {
                        if failure.is_none_or(|k| self.0[idx].plan.name < self.0[k].plan.name) {
                            failure = Some(idx);
                        }
                    }
                }
            }
            if ms % 25 != 0 && pending && failure.is_none() {
                continue;
            }
            for &task in &active {
                let g = &mut self.0[task];
                let r = g.task.record();
                let times_ms = (g.sent..r.rows.len())
                    .map(|i| {
                        let (burst, sample) = if g.plan.continuous {
                            (0, i)
                        } else {
                            (i / g.plan.samples, i % g.plan.samples)
                        };
                        r.starts_ms[burst] as f64 + (sample + 1) as f64 * 1000. / r.hz as f64
                    })
                    .collect();
                emit(Frame {
                    task,
                    name: &g.plan.name,
                    channels: &r.channels,
                    unit: &r.unit,
                    hz: r.hz,
                    offset: g.sent,
                    ms: r.elapsed_ms,
                    status: &r.status,
                    rows: &r.rows[g.sent..],
                    times_ms,
                })?;
                g.sent = r.rows.len();
            }
            if let Some(idx) = failure {
                let g = &self.0[idx];
                let code = if g.task.record().status == "overflow" {
                    "LIMIT"
                } else {
                    "TIMEOUT"
                };
                return Err(Diagnostic::new(code, &g.plan.name));
            }
            active.retain(|&idx| self.0[idx].task.record().status == "pending");
            if !pending {
                return Ok(());
            }
        }
        Err(Diagnostic::new("TIMEOUT", "daq"))
    }
    fn collect(mut self, mut emit: impl FnMut(Frame<'_>) -> Result<()>) -> Result<Vec<Group>> {
        let outcome = self.tick(&mut emit);
        for g in &mut self.0 {
            g.task.stop()?;
            g.task.release()?;
        }
        outcome?;
        Ok(self.0)
    }
}
pub fn materialize(p: &Project, emit: impl FnMut(Frame<'_>) -> Result<()>) -> Result<Project> {
    let groups = Batch::prepare(p)?.collect(emit)?;
    let mut q = p.clone();
    for g in groups {
        for (i, c) in g.bindings {
            q.graph.nodes[i].op = Op::Constant(Value::Array(
                g.task.record().rows.iter().map(|row| row[c]).collect(),
            ));
        }
    }
    Ok(q)
}
