//! Scenario 1. Join clocked mock output and camera events by explicit generation.
//! No hardware, real time, external file paths or automatic start.
use crate::{
    daq::{Plan, Task},
    frame_sequence::{SequenceReport, SequenceTracker},
};
use onm_core::{Diagnostic, recovery::cleanup};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

fn one() -> usize {
    1
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub plan: Plan,
    #[serde(default)]
    pub generation_notifications: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default = "one")]
    pub width: usize,
    #[serde(default = "one")]
    pub height: usize,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub fail_stop: bool,
    #[serde(default)]
    pub fail_release: bool,
}

/// Times are absolute virtual milliseconds since start. Generations start at
/// one. Camera numbers come from the source, so zero is a valid first number.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    Done {
        ms: u32,
        generation: u32,
    },
    Image {
        ms: u32,
        generation: u32,
        number: u64,
        pixels: Vec<u8>,
    },
    Cancel {
        ms: u32,
    },
}

impl Event {
    fn ms(&self) -> u32 {
        match self {
            Self::Done { ms, .. } | Self::Image { ms, .. } | Self::Cancel { ms } => *ms,
        }
    }
}

impl Scenario {
    fn validate(&self) -> Result<(), Diagnostic> {
        let p = &self.plan;
        p.validate()?;
        if !self.generation_notifications {
            return Err(Diagnostic::new("UNSUPPORTED", "generation_notifications"));
        }
        if self.auto_start || p.continuous || p.trigger.is_none() || p.values.is_empty() {
            return Err(Diagnostic::new("DAQ", "finite_output"));
        }
        if self.events.len() > 256 {
            return Err(Diagnostic::new("LIMIT", "events"));
        }
        if self.events.windows(2).any(|w| w[0].ms() > w[1].ms()) {
            return Err(Diagnostic::new("DAQ", "event_order"));
        }
        let mut remaining = 1024 * 1024;
        let size = self
            .width
            .checked_mul(self.height)
            .filter(|&s| (1..=remaining).contains(&s))
            .ok_or_else(|| Diagnostic::new("DAQ", "dimensions"))?;
        for event in &self.events {
            if let Event::Image { pixels, .. } = event {
                if pixels.len() != size {
                    return Err(Diagnostic::new("DAQ", "pixels"));
                }
                remaining = remaining
                    .checked_sub(size)
                    .ok_or_else(|| Diagnostic::new("LIMIT", "pixels"))?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct Commit {
    pub generation: u32,
    pub number: u64,
    pub sequence: SequenceReport,
    pub pixels: Vec<u8>,
    pub image_ms: u32,
    pub done_ms: u32,
    pub ms: u32,
    pub rows: Vec<Vec<f64>>,
}

#[derive(Debug, Serialize)]
pub struct Fault {
    pub code: String,
    pub node: String,
}

impl From<Diagnostic> for Fault {
    fn from(d: Diagnostic) -> Self {
        Self {
            code: d.code.into(),
            node: d.node,
        }
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    /// Dimensions of the one-byte grayscale images retained in commits.
    pub width: usize,
    pub height: usize,
    /// Samples per channel accepted once, before any trigger.
    pub accepted: usize,
    pub starts_ms: Vec<u32>,
    /// Total generated samples per channel across all bursts.
    pub generated: usize,
    pub elapsed_ms: u32,
    pub ignored: usize,
    pub ignored_edges: usize,
    pub commits: Vec<Commit>,
    pub stopped: bool,
    pub released: bool,
    pub primary: Option<Fault>,
    pub related: Vec<Fault>,
}

struct Image {
    ms: u32,
    number: u64,
    pixels: Vec<u8>,
    sequence: SequenceReport,
}

#[derive(Default)]
struct Pending {
    image: Option<Image>,
    done: Option<u32>,
}

struct Join {
    // A slot becomes None exactly once, at commit. Delayed events cannot
    // reopen it or be substituted for a different pending generation.
    slots: Vec<Option<Pending>>,
    numbers: BTreeSet<u64>,
    tracker: SequenceTracker,
}

impl Join {
    fn accept(
        &mut self,
        task: &Task,
        event: Event,
        samples: usize,
        commits: &mut Vec<Commit>,
    ) -> Result<bool, Diagnostic> {
        let generation = match event {
            Event::Cancel { .. } => return Err(Diagnostic::new("CANCELLED", "cancel")),
            Event::Image { generation, .. } | Event::Done { generation, .. } => generation,
        };
        let r = task.record();
        if generation == 0 || generation as usize > r.starts_ms.len() {
            return Ok(false);
        }
        let index = generation as usize - 1;
        let slot = &mut self.slots[index];
        let Some(pending) = slot else {
            return Ok(false);
        };
        let end = (index + 1) * samples;
        match event {
            Event::Done { ms, .. } if pending.done.is_none() && r.rows.len() >= end => {
                pending.done = Some(ms);
            }
            Event::Image {
                ms, number, pixels, ..
            } if pending.image.is_none() && self.numbers.insert(number) => {
                pending.image = Some(Image {
                    ms,
                    number,
                    pixels,
                    sequence: self.tracker.observe(number),
                });
            }
            _ => return Ok(false),
        }
        let Some(done_ms) = pending.done else {
            return Ok(true);
        };
        let Some(image) = pending.image.take() else {
            return Ok(true);
        };
        let commit = Commit {
            generation,
            number: image.number,
            sequence: image.sequence,
            pixels: image.pixels,
            image_ms: image.ms,
            done_ms,
            ms: image.ms.max(done_ms),
            rows: r.rows[end - samples..end].to_vec(),
        };
        *slot = None;
        commits.push(commit);
        Ok(true)
    }
}

// Keep a separate wait clock. The DAQ clock stops at the last generated
// sample even when an image or explicit notification is still outstanding.
fn advance(task: &mut Task, report: &mut Report, ms: u32) -> Result<(), Diagnostic> {
    report.elapsed_ms = ms;
    if task.record().status == "pending" && task.advance_to(ms)? == "overflow" {
        report.elapsed_ms = task.record().elapsed_ms;
        return Err(Diagnostic::new("LIMIT", "capacity"));
    }
    Ok(())
}

fn execute(
    task: &mut Task,
    events: Vec<Event>,
    bursts: usize,
    deadline: u32,
    report: &mut Report,
) -> Result<(), Diagnostic> {
    let mut join = Join {
        slots: (0..bursts).map(|_| Some(Pending::default())).collect(),
        numbers: BTreeSet::new(),
        tracker: SequenceTracker::default(),
    };
    task.start()?;
    for event in events {
        if event.ms() > deadline {
            break;
        }
        advance(task, report, event.ms())?;
        if !join.accept(task, event, report.accepted, &mut report.commits)? {
            report.ignored += 1;
        }
        if report.commits.len() == bursts {
            return Ok(());
        }
    }
    advance(task, report, deadline)?;
    let record = task.record();
    let missing = if record.rows.len() < record.starts_ms.len() * report.accepted {
        "output"
    } else if record.starts_ms.len() < bursts {
        "trigger"
    } else if join.slots.iter().flatten().any(|s| s.done.is_none()) {
        "notification"
    } else {
        "image"
    };
    Err(Diagnostic::new("TIMEOUT", missing))
}

/// Invalid configuration returns Err before starting. Once accepted, a run
/// always reports its primary outcome and both cleanup results. Earlier
/// commits are retained if a later burst fails or the run is cancelled.
pub fn run(scenario: Scenario) -> Result<Report, Diagnostic> {
    scenario.validate()?;
    let plan = scenario.plan;
    let mut report = Report {
        width: scenario.width,
        height: scenario.height,
        accepted: plan.samples,
        ..Report::default()
    };
    let bursts = 1 + plan.repeats as usize;
    let deadline = plan.deadline_ms;
    let mut task = Task::new(plan)?;
    let primary = execute(&mut task, scenario.events, bursts, deadline, &mut report).err();
    let record = task.record();
    report.generated = record.rows.len();
    report.starts_ms.clone_from(&record.starts_ms);
    report.ignored_edges = record.ignored;

    enum Step {
        Stop,
        Release,
    }
    let outcome = cleanup(primary, vec![Step::Release, Step::Stop], |step| {
        match step {
            Step::Stop => {
                // Inject a failed acknowledgement after halting the virtual
                // clock. Release remains possible but stop is unconfirmed.
                task.stop()?;
                if scenario.fail_stop {
                    return Err(Diagnostic::new("IO", "stop"));
                }
                report.stopped = true;
            }
            Step::Release => {
                if scenario.fail_release {
                    return Err(Diagnostic::new("IO", "release"));
                }
                task.release()?;
                report.released = true;
            }
        }
        Ok(())
    });
    report.primary = outcome.primary.map(Fault::from);
    report.related = outcome.related.into_iter().map(Fault::from).collect();
    Ok(report)
}
