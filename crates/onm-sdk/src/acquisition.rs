//! Preflight all main-graph virtual sources, then advance one common clock.
//! Publish the arrays atomically only after every acquisition succeeds.
use crate::daq::{Plan, Task};
use onm_core::{Diagnostic, Op, Project, Value, recovery::cleanup, validate_project};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, Diagnostic>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupAction {
    Stop,
    Release,
}

/// A single attempt, including successful actions on an otherwise failed run.
#[derive(Debug, PartialEq, Eq)]
pub struct CleanupStep {
    pub task: String,
    pub action: CleanupAction,
    pub outcome: Result<()>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AcquisitionFailure {
    /// Acquisition or frame delivery error, otherwise the first cleanup error.
    pub primary: Diagnostic,
    /// A later frame delivery failure, then cleanup errors in attempt order.
    pub related: Vec<Diagnostic>,
    /// An empty log indicates failure before the batch was started.
    pub cleanup: Vec<CleanupStep>,
}

impl From<Diagnostic> for AcquisitionFailure {
    fn from(primary: Diagnostic) -> Self {
        Self {
            primary,
            related: Vec::new(),
            cleanup: Vec::new(),
        }
    }
}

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
    fn tick(
        &mut self,
        emit: &mut impl FnMut(Frame<'_>) -> Result<()>,
    ) -> std::result::Result<(), AcquisitionFailure> {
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
            // Acquisition precedes frame delivery, even if the first frame
            // sent at this instant belongs to a different, healthy task.
            let mut failure = failure.map(|idx| {
                let g = &self.0[idx];
                let code = if g.task.record().status == "overflow" {
                    "LIMIT"
                } else {
                    "TIMEOUT"
                };
                AcquisitionFailure::from(Diagnostic::new(code, &g.plan.name))
            });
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
                if let Err(error) = emit(Frame {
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
                }) {
                    if let Some(first) = &mut failure {
                        first.related.push(error);
                        break;
                    }
                    return Err(error.into());
                }
                g.sent = r.rows.len();
            }
            if let Some(first) = failure {
                return Err(first);
            }
            active.retain(|&idx| self.0[idx].task.record().status == "pending");
            if !pending {
                return Ok(());
            }
        }
        Err(Diagnostic::new("TIMEOUT", "daq").into())
    }
    fn collect(
        mut self,
        mut emit: impl FnMut(Frame<'_>) -> Result<()>,
    ) -> std::result::Result<Vec<Group>, AcquisitionFailure> {
        let outcome = self.tick(&mut emit);
        self.finish(outcome)?;
        Ok(self.0)
    }

    fn finish(
        &mut self,
        outcome: std::result::Result<(), AcquisitionFailure>,
    ) -> std::result::Result<(), AcquisitionFailure> {
        use CleanupAction::{Release, Stop};
        // cleanup pops the stack in reverse order. Keep actions separate so
        // even a failed stop cannot skip release or strand an earlier task.
        let actions = (0..self.0.len())
            .flat_map(|i| [(i, Release), (i, Stop)])
            .collect();
        let (primary, mut related) = match outcome {
            Ok(()) => (None, Vec::new()),
            Err(failure) => (Some(failure.primary), failure.related),
        };
        let report = cleanup(primary, actions, |&(i, action)| match action {
            Stop => self.0[i].task.stop(),
            Release => self.0[i].task.release(),
        });
        let Some(primary) = report.primary else {
            return Ok(());
        };
        related.extend(report.related);
        Err(AcquisitionFailure {
            primary,
            related,
            cleanup: report
                .releases
                .into_iter()
                .map(|((i, action), outcome)| CleanupStep {
                    task: self.0[i].plan.name.clone(),
                    action,
                    outcome,
                })
                .collect(),
        })
    }
}

/// Compatibility entry point returning only the primary error.
pub fn materialize(p: &Project, emit: impl FnMut(Frame<'_>) -> Result<()>) -> Result<Project> {
    materialize_detailed(p, emit).map_err(|failure| failure.primary)
}

/// Publish a snapshot only after every group has stopped and released.
/// On failure, retain each task's cleanup outcome beside the primary cause.
pub fn materialize_detailed(
    p: &Project,
    emit: impl FnMut(Frame<'_>) -> Result<()>,
) -> std::result::Result<Project, AcquisitionFailure> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daq::State;
    use CleanupAction::{Release, Stop};

    fn sample() -> Project {
        Project::read(include_bytes!("../../../examples/daq/synchronized.onm")).unwrap()
    }

    fn order(failure: &AcquisitionFailure) -> Vec<(&str, CleanupAction)> {
        failure
            .cleanup
            .iter()
            .map(|step| (step.task.as_str(), step.action))
            .collect()
    }

    #[test]
    fn frame_failure_keeps_primary_and_reverse_cleanup_log() {
        let project = sample();
        let failure =
            materialize_detailed(&project, |_| Err(Diagnostic::new("IO", "sink"))).unwrap_err();
        assert_eq!(failure.primary, Diagnostic::new("IO", "sink"));
        assert!(failure.related.is_empty());
        assert_eq!(
            order(&failure),
            [
                ("信号", Stop),
                ("信号", Release),
                ("電圧", Stop),
                ("電圧", Release)
            ]
        );
        assert!(failure.cleanup.iter().all(|step| step.outcome.is_ok()));
        assert_eq!(project, sample());
        assert_eq!(
            materialize(&project, |_| Err(Diagnostic::new("IO", "sink"))).unwrap_err(),
            failure.primary
        );
    }

    #[test]
    fn terminal_frame_error_follows_known_acquisition_failure() {
        for (field, value, ms, code) in [
            ("deadline_ms", 51, 51, "TIMEOUT"),
            ("capacity", 5, 60, "LIMIT"),
        ] {
            let mut project = sample();
            let Op::Acquire { plan, .. } = &mut project.graph.nodes[2].op else {
                unreachable!()
            };
            plan[field] = value.into();
            for _ in 0..2 {
                let sink = |frame: Frame<'_>| {
                    if frame.ms == ms {
                        Err(Diagnostic::new("IO", "sink"))
                    } else {
                        Ok(())
                    }
                };
                let failure = materialize_detailed(&project, sink).unwrap_err();
                assert_eq!(failure.primary, Diagnostic::new(code, "信号"));
                assert_eq!(failure.related, [Diagnostic::new("IO", "sink")]);
                assert_eq!(failure.cleanup.len(), 4);
                assert!(failure.cleanup.iter().all(|step| step.outcome.is_ok()));
                assert_eq!(materialize(&project, sink).unwrap_err(), failure.primary);
                project.graph.nodes.swap(0, 2);
            }
        }
    }

    #[test]
    fn partial_start_failure_still_attempts_every_action() {
        let mut batch = Batch::prepare(&sample()).unwrap();
        // Force an invalid handle using only the virtual task state machine.
        batch.0[1].task.stop().unwrap();
        batch.0[1].task.release().unwrap();
        let Err(failure) = batch.collect(|_| panic!("unexpected frame")) else {
            panic!("released task started");
        };
        assert_eq!(failure.primary, Diagnostic::new("DAQ", "start"));
        assert_eq!(
            failure.related,
            [
                Diagnostic::new("DAQ", "stop"),
                Diagnostic::new("DAQ", "release")
            ]
        );
        assert_eq!(
            order(&failure),
            [
                ("信号", Stop),
                ("信号", Release),
                ("電圧", Stop),
                ("電圧", Release)
            ]
        );
        assert_eq!(failure.cleanup[0].outcome, Err(failure.related[0].clone()));
        assert_eq!(failure.cleanup[1].outcome, Err(failure.related[1].clone()));
        assert!(failure.cleanup[2..].iter().all(|step| step.outcome.is_ok()));
    }

    #[test]
    fn first_cleanup_error_after_success_is_primary() {
        let mut batch = Batch::prepare(&sample()).unwrap();
        let outcome = batch.tick(&mut |_| Ok(()));
        assert!(outcome.is_ok());
        batch.0[1].task.stop().unwrap();
        batch.0[1].task.release().unwrap();
        let failure = batch.finish(outcome).unwrap_err();
        assert_eq!(failure.primary, Diagnostic::new("DAQ", "stop"));
        assert_eq!(failure.related, [Diagnostic::new("DAQ", "release")]);
        assert_eq!(batch.0[0].task.record().state, State::Released);
    }

    #[test]
    fn preflight_failure_has_no_cleanup_or_emission() {
        let mut project = sample();
        project.graph.nodes[1].inputs[0] = "missing".into();
        let failure = materialize_detailed(&project, |_| panic!("unexpected frame")).unwrap_err();
        assert_eq!(failure.primary.code, "UNKNOWN_NODE");
        assert!(failure.cleanup.is_empty());
        assert!(failure.related.is_empty());
    }
}
