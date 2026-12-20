//! Deterministic virtual DAQ. All time is measured from start, in integer milliseconds.
//! No path, transport or hardware selector is accepted from a recording plan.
use onm_core::Diagnostic;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
type Result<T> = std::result::Result<T, Diagnostic>;
fn bad(field: &str) -> Diagnostic {
    Diagnostic::new("DAQ", field)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Edge {
    Rising,
    Falling,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub ms: u32,
    pub edge: Edge,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub device: String,
    pub name: String,
    pub channels: Vec<String>,
    pub hz: u32,
    pub samples: usize,
    pub capacity: usize,
    pub deadline_ms: u32,
    pub trigger: Option<Edge>,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub repeats: u32,
    #[serde(default)]
    pub continuous: bool,
    #[serde(default)]
    pub values: Vec<Vec<f64>>,
    pub pulse: Option<Pulse>,
    pub count_edge: Option<Edge>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pulse {
    pub period: usize,
    pub high: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Ready,
    Armed,
    Running,
    Complete,
    Stopped,
    Released,
}
#[derive(Debug, Serialize)]
pub struct Record {
    pub channels: Vec<String>,
    pub unit: String,
    pub hz: u32,
    pub capacity: usize,
    pub state: State,
    pub status: String,
    pub elapsed_ms: u32,
    pub starts_ms: Vec<u32>,
    pub ignored: usize,
    pub rows: Vec<Vec<f64>>,
    pub history: Vec<State>,
}
pub const CHANNELS: [&str; 11] = [
    "ai0", "ai1", "ao0", "ao1", "di0", "di1", "di2", "do0", "do1", "ci0", "co0",
];
pub const LIMIT: usize = 8192;

impl Plan {
    pub fn validate(&self) -> Result<()> {
        if self.device != "mock0" || self.name.trim().is_empty() {
            return Err(bad("device/name"));
        }
        if self.channels.is_empty()
            || self
                .channels
                .iter()
                .any(|s| !CHANNELS.contains(&s.as_str()))
            || self.channels.iter().collect::<BTreeSet<_>>().len() != self.channels.len()
        {
            return Err(bad("channels"));
        }
        let kind = &self.channels[0][..2];
        if self.channels.iter().any(|s| &s[..2] != kind) {
            return Err(bad("channels"));
        }
        if !(1..=100_000).contains(&self.hz) || !(1..=60000).contains(&self.deadline_ms) {
            return Err(bad("hz/deadline_ms"));
        }
        if !(1..=LIMIT).contains(&self.capacity)
            || !(1..=LIMIT).contains(&self.samples)
            || self.repeats > 64
            || self.samples * (1 + self.repeats as usize) > LIMIT
        {
            return Err(bad("samples/capacity"));
        }
        if self.continuous && self.repeats != 0
            || self.trigger.is_none() && (!self.events.is_empty() || self.repeats != 0)
            || self.events.len() > 256
            || self.events.windows(2).any(|p| p[0].ms > p[1].ms)
        {
            return Err(bad("trigger/events"));
        }
        if (kind == "co") != self.pulse.is_some()
            || self
                .pulse
                .as_ref()
                .is_some_and(|p| p.high == 0 || p.high >= p.period || p.period > LIMIT)
            || (kind == "ci") != self.count_edge.is_some()
        {
            return Err(bad("pulse/count_edge"));
        }
        if matches!(kind, "ao" | "do") {
            if self.continuous
                || self.values.len() != self.samples
                || self.values.iter().any(|row| {
                    row.len() != self.channels.len()
                        || row.iter().any(|v| {
                            if kind == "ao" {
                                !(-10.0..=10.0).contains(v)
                            } else {
                                !matches!(*v, 0.0 | 1.0)
                            }
                        })
                })
            {
                return Err(bad("values"));
            }
        } else if !self.values.is_empty() {
            return Err(bad("values"));
        }
        Ok(())
    }
}

/// The task owns one virtual device. Multiple tasks do not share line state.
pub struct Task {
    p: Plan,
    r: Record,
    index: usize,
    last_edge: Option<u32>,
}
impl Task {
    pub fn new(p: Plan) -> Result<Self> {
        p.validate()?;
        let unit = match &p.channels[0][..2] {
            "ai" | "ao" => "V",
            "ci" => "count",
            _ => "bit",
        };
        let r = Record {
            channels: p.channels.clone(),
            unit: unit.into(),
            hz: p.hz,
            capacity: p.capacity,
            state: State::Ready,
            status: "ready".into(),
            elapsed_ms: 0,
            starts_ms: vec![],
            ignored: 0,
            rows: vec![],
            history: vec![State::Ready],
        };
        Ok(Self {
            p,
            r,
            index: 0,
            last_edge: None,
        })
    }
    pub fn record(&self) -> &Record {
        &self.r
    }
    fn set(&mut self, state: State) {
        self.r.state = state;
        self.r.history.push(state)
    }
    pub fn start(&mut self) -> Result<()> {
        if !matches!(self.r.state, State::Ready | State::Stopped) {
            return Err(bad("start"));
        }
        self.r.rows.clear();
        self.r.starts_ms.clear();
        self.r.elapsed_ms = 0;
        self.r.ignored = 0;
        self.index = 0;
        self.last_edge = None;
        self.r.history = vec![State::Ready];
        self.r.status = "pending".into();
        if self.p.trigger.is_some() {
            self.set(State::Armed)
        } else {
            self.begin(0)
        }
        Ok(())
    }
    fn begin(&mut self, ms: u32) {
        self.r.starts_ms.push(ms);
        self.set(State::Running)
    }
    fn row(&self, i: usize) -> Vec<f64> {
        if !self.p.values.is_empty() {
            return self.p.values[i].clone();
        }
        self.p
            .channels
            .iter()
            .map(|c| match c.as_str() {
                "ai0" => 5. * (std::f64::consts::TAU * (i % 32) as f64 / 32.).sin(),
                "ai1" => (i % 21) as f64 - 10.,
                "di0" | "di1" | "di2" => ((i >> (c.as_bytes()[2] - b'0')) & 1) as f64,
                "ci0" => ((i + usize::from(self.p.count_edge == Some(Edge::Rising))) / 2) as f64,
                "co0" => {
                    let p = self.p.pulse.as_ref().unwrap();
                    f64::from(i % p.period < p.high)
                }
                _ => unreachable!(),
            })
            .collect()
    }
    // Evaluate from absolute time to avoid drift across successive waits.
    fn advance(&mut self, until: u32) {
        if self.r.state != State::Running {
            return;
        }
        let start = *self.r.starts_ms.last().unwrap();
        let n = ((until - start) as u64 * self.p.hz as u64 / 1000) as usize;
        let limit = if self.p.continuous {
            n
        } else {
            n.min(self.p.samples)
        };
        let offset = (self.r.starts_ms.len() - 1) * self.p.samples;
        for i in self.r.rows.len() - offset..limit {
            if self.r.rows.len() == self.p.capacity {
                self.r.elapsed_ms = start + ((i + 1) * 1000).div_ceil(self.p.hz as usize) as u32;
                self.r.status = "overflow".into();
                self.set(State::Stopped);
                return;
            }
            self.r.rows.push(self.row(i));
        }
        if !self.p.continuous && n >= self.p.samples {
            self.r.elapsed_ms = start + (self.p.samples * 1000).div_ceil(self.p.hz as usize) as u32;
            if self.r.starts_ms.len() <= self.p.repeats as usize {
                self.set(State::Armed)
            } else {
                self.r.status = "complete".into();
                self.set(State::Complete)
            }
        }
    }
    pub fn wait(&mut self) -> Result<&str> {
        self.advance_to(self.p.deadline_ms)
    }
    /// Advance a shared virtual clock, preserving trigger and sample cursors.
    pub fn advance_to(&mut self, ms: u32) -> Result<&str> {
        if ms < self.r.elapsed_ms {
            return Err(bad("clock"));
        }
        let until = ms.min(self.p.deadline_ms);
        if self.r.status != "pending" {
            return Err(bad("wait"));
        }
        if !matches!(self.r.state, State::Armed | State::Running) {
            return Err(bad("wait"));
        }
        while let Some(e) = self.p.events.get(self.index).cloned() {
            if e.ms > until {
                break;
            }
            self.index += 1;
            self.advance(e.ms);
            if matches!(self.r.state, State::Stopped | State::Complete) {
                return Ok(&self.r.status);
            }
            if self.r.state == State::Armed
                && Some(e.edge) == self.p.trigger
                && self.last_edge != Some(e.ms)
            {
                self.last_edge = Some(e.ms);
                self.begin(e.ms);
            } else {
                self.r.ignored += 1
            }
        }
        self.advance(until);
        if matches!(self.r.state, State::Running | State::Armed) {
            self.r.elapsed_ms = until;
            if until < self.p.deadline_ms {
                return Ok(&self.r.status);
            }
            self.r.status = if self.p.continuous && self.r.state == State::Running {
                "window_end"
            } else {
                "timeout"
            }
            .into();
        }
        Ok(&self.r.status)
    }
    pub fn stop(&mut self) -> Result<()> {
        if self.r.state == State::Released {
            return Err(bad("stop"));
        }
        if self.r.state != State::Stopped {
            self.set(State::Stopped)
        }
        Ok(())
    }
    pub fn release(&mut self) -> Result<()> {
        if self.r.state != State::Stopped {
            return Err(bad("release"));
        }
        self.set(State::Released);
        Ok(())
    }
    pub fn run(mut self) -> Result<Record> {
        self.start()?;
        self.wait()?;
        self.stop()?;
        self.release()?;
        Ok(self.r)
    }
}

/// On-demand point I/O has no sample clock. Only host code can pass an
/// adapter and a grant. No serializable plan can select this backend.
pub enum Point<'a, S: crate::device::DeviceSdk> {
    Virtual(&'a mut f64),
    Adapter {
        device: &'a mut crate::device::DeviceAdapter<S>,
        principal: &'a str,
        grant: Option<&'a crate::device::DeviceGrant>,
    },
}
impl<S: crate::device::DeviceSdk> Point<'_, S> {
    pub fn read(&mut self) -> Result<f64> {
        match self {
            Self::Virtual(value) if value.is_finite() => Ok(**value),
            Self::Virtual(_) => Err(bad("point")),
            Self::Adapter {
                device,
                principal,
                grant,
            } => device.read(principal, *grant),
        }
    }
    pub fn write(&mut self, volts: f64) -> Result<()> {
        if !(-10.0..=10.0).contains(&volts) {
            return Err(bad("volts"));
        }
        match self {
            Self::Virtual(value) => {
                **value = volts;
                Ok(())
            }
            Self::Adapter {
                device,
                principal,
                grant,
            } => device.write(principal, *grant, volts),
        }
    }
}
