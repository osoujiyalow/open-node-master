//! TIM-001..005, 007, 008. All scheduling and differences use monotonic
//! nanoseconds. A wall timestamp is metadata only and cannot be a deadline.
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

type Result<T> = std::result::Result<T, &'static str>;

/// Grid times are origin + n * period for n >= 0. Even when already on
/// the grid a boundary wait advances to the following tick.
pub fn boundary_ns(origin: u64, period: u64, after: u64) -> Result<u64> {
    if period == 0 {
        return Err("TIME_CONFIG");
    }
    if after < origin {
        return Ok(origin);
    }
    let wait = period - (after - origin) % period;
    after.checked_add(wait).ok_or("TIME_RANGE")
}

/// Skip past ticks in constant time. If work finishes exactly on a later
/// boundary it can be used immediately, without adding a whole extra period.
pub fn next_tick_ns(origin: u64, period: u64, start: u64, finish: u64) -> Result<u64> {
    if finish < start {
        return Err("TIME_RANGE");
    }
    boundary_ns(origin, period, start.max(finish.saturating_sub(1)))
}

// Never recycle an identity, even if a clock is dropped or restarted.
fn fresh_id() -> Result<u64> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut id = NEXT.load(Ordering::Relaxed);
    loop {
        let next = id.checked_add(1).ok_or("TIME_RANGE")?;
        match NEXT.compare_exchange_weak(id, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return Ok(id),
            Err(actual) => id = actual,
        }
    }
}

/// Process-local monotonic instant. No ordering across unrelated clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    id: u64,
    ns: u64,
}

impl Stamp {
    pub fn nanos(self) -> u64 {
        self.ns
    }

    fn check_clock(self, other: Self) -> Result<()> {
        if self.id == other.id {
            Ok(())
        } else {
            Err("TIME_RANGE")
        }
    }

    /// The first deadline on this origin's grid strictly after `after`.
    pub fn boundary(self, period_ns: u64, after: Self) -> Result<Self> {
        self.check_clock(after)?;
        Ok(Self {
            id: self.id,
            ns: boundary_ns(self.ns, period_ns, after.ns)?,
        })
    }
}

pub fn elapsed_ns(start: Stamp, end: Stamp) -> Result<u64> {
    start.check_clock(end)?;
    end.ns.checked_sub(start.ns).ok_or("TIME_RANGE")
}

pub fn overrun_ns(deadline: Stamp, finish: Stamp) -> Result<u64> {
    deadline.check_clock(finish)?;
    Ok(finish.ns.saturating_sub(deadline.ns))
}

/// Manually advanced monotonic clock. Restart invalidates prior stamps.
#[derive(Debug)]
pub struct VirtualClock(Stamp);

impl VirtualClock {
    pub fn new() -> Result<Self> {
        Ok(Self(Stamp {
            id: fresh_id()?,
            ns: 0,
        }))
    }

    pub fn now(&self) -> Stamp {
        self.0
    }

    pub fn advance_to(&mut self, ns: u64) -> Result<Stamp> {
        if ns < self.0.ns {
            return Err("TIME_RANGE");
        }
        self.0.ns = ns;
        Ok(self.now())
    }

    pub fn restart(&mut self) -> Result<()> {
        *self = Self::new()?;
        Ok(())
    }
}

/// Clones share a single monotonic time base for parallel workers.
#[derive(Clone, Debug)]
pub struct MonotonicClock {
    id: u64,
    origin: Instant,
}

impl MonotonicClock {
    pub fn new() -> Result<Self> {
        Ok(Self {
            id: fresh_id()?,
            origin: Instant::now(),
        })
    }

    pub fn origin(&self) -> Stamp {
        Stamp { id: self.id, ns: 0 }
    }

    pub fn now(&self) -> Result<Stamp> {
        let elapsed = Instant::now()
            .checked_duration_since(self.origin)
            .ok_or("TIME_RANGE")?;
        let ns = u64::try_from(elapsed.as_nanos()).map_err(|_| "TIME_RANGE")?;
        Ok(Stamp { id: self.id, ns })
    }

    /// Use the same absolute deadline on every wake. Actual elapsed time
    /// can exceed the request because host scheduling is not real time.
    #[cfg(not(target_family = "wasm"))]
    pub fn wait_until(
        &self,
        deadline: Deadline,
        token: &crate::task_group::Cancellation,
    ) -> Result<Wait> {
        loop {
            match deadline.poll(self.now()?, token.is_cancelled())? {
                Wait::Pending { remaining_ns } => {
                    if token.wait(std::time::Duration::from_nanos(remaining_ns)) {
                        return Ok(Wait::Cancelled);
                    }
                }
                outcome => return Ok(outcome),
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    Pending { remaining_ns: u64 },
    Elapsed { elapsed_ns: u64 },
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timeout {
    Pending,
    Ready,
    Expired,
    Cancelled,
}

/// Construct once at entry, then reuse for retries. A cancelled operation
/// must leave the wait loop and must not commit a result.
#[derive(Debug, Clone, Copy)]
pub struct Deadline {
    start: Stamp,
    due: Stamp,
}

impl Deadline {
    pub fn after(start: Stamp, duration_ns: impl TryInto<u64>) -> Result<Self> {
        let duration = duration_ns.try_into().map_err(|_| "TIME_CONFIG")?;
        let ns = start.ns.checked_add(duration).ok_or("TIME_RANGE")?;
        Ok(Self {
            start,
            due: Stamp { ns, ..start },
        })
    }

    pub fn at(start: Stamp, due: Stamp) -> Result<Self> {
        elapsed_ns(start, due)?;
        Ok(Self { start, due })
    }

    pub fn due(self) -> Stamp {
        self.due
    }

    pub fn poll(self, now: Stamp, cancelled: bool) -> Result<Wait> {
        let elapsed_ns = elapsed_ns(self.start, now)?;
        Ok(if cancelled {
            Wait::Cancelled
        } else if now.ns >= self.due.ns {
            Wait::Elapsed { elapsed_ns }
        } else {
            Wait::Pending {
                remaining_ns: self.due.ns - now.ns,
            }
        })
    }

    /// Readiness at the exact deadline is accepted, but not after it.
    pub fn timeout(self, now: Stamp, ready: bool, cancelled: bool) -> Result<Timeout> {
        Ok(match self.poll(now, cancelled)? {
            Wait::Cancelled => Timeout::Cancelled,
            _ if ready && now.ns <= self.due.ns => Timeout::Ready,
            Wait::Elapsed { .. } => Timeout::Expired,
            Wait::Pending { .. } => Timeout::Pending,
        })
    }
}

/// UTC nanoseconds since the Unix epoch. The offline WASI host only supplies
/// a monotonic timer, so it cannot provide a UTC sample.
#[cfg(target_family = "wasm")]
pub fn utc_now_ns() -> Option<i128> {
    None
}

#[cfg(not(target_family = "wasm"))]
pub fn utc_now_ns() -> Option<i128> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let wall = std::panic::catch_unwind(SystemTime::now).ok()?;
    Some(match wall.duration_since(UNIX_EPOCH) {
        Ok(t) => t.as_nanos() as i128,
        Err(e) => -(e.duration().as_nanos() as i128),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const MS: u64 = 1_000_000;

    #[test]
    fn relative_wait_measures_late_wake_and_rejects_negative_durations() {
        let mut clock = VirtualClock::new().unwrap();
        let start = clock.advance_to(10 * MS).unwrap();
        assert_eq!(Deadline::after(start, -1).unwrap_err(), "TIME_CONFIG");
        assert_eq!(Deadline::after(start, u64::MAX).unwrap_err(), "TIME_RANGE");
        let wait = Deadline::after(start, 3 * MS).unwrap();
        let early = clock.advance_to(12 * MS).unwrap();
        assert_eq!(
            wait.poll(early, false),
            Ok(Wait::Pending { remaining_ns: MS })
        );
        assert_eq!(wait.poll(early, true), Ok(Wait::Cancelled));
        let late = clock.advance_to(14 * MS).unwrap();
        assert_eq!(
            wait.poll(late, false),
            Ok(Wait::Elapsed { elapsed_ns: 4 * MS })
        );
        assert_eq!(overrun_ns(wait.due(), early), Ok(0));
        assert_eq!(overrun_ns(wait.due(), wait.due()), Ok(0));
        assert_eq!(overrun_ns(wait.due(), late), Ok(MS));
    }

    #[test]
    fn fixed_deadline_survives_retry_and_distinguishes_cancel() {
        let mut clock = VirtualClock::new().unwrap();
        let deadline = Deadline::after(clock.now(), 10 * MS).unwrap();
        let t7 = clock.advance_to(7 * MS).unwrap();
        assert_eq!(deadline.timeout(t7, false, false), Ok(Timeout::Pending));
        let t8 = clock.advance_to(8 * MS).unwrap();
        assert_eq!(deadline.timeout(t8, false, true), Ok(Timeout::Cancelled));
        let t10 = clock.advance_to(10 * MS).unwrap();
        assert_eq!(deadline.timeout(t10, false, false), Ok(Timeout::Expired));
        assert_eq!(deadline.timeout(t10, true, false), Ok(Timeout::Ready));
        assert_eq!(deadline.timeout(t10, true, true), Ok(Timeout::Cancelled));
        let late = clock.advance_to(10 * MS + 1).unwrap();
        assert_eq!(deadline.timeout(late, true, false), Ok(Timeout::Expired));
    }

    #[test]
    fn distinct_identities_after_restart_and_no_millisecond_wrap() {
        let mut clock = VirtualClock::new().unwrap();
        let before = u64::from(u32::MAX) * MS;
        let a = clock.advance_to(before).unwrap();
        let b = clock.advance_to(before + MS).unwrap();
        assert_eq!(elapsed_ns(a, b), Ok(MS));
        assert_eq!(elapsed_ns(b, a), Err("TIME_RANGE"));
        assert_eq!(clock.advance_to(before), Err("TIME_RANGE"));
        assert_eq!(clock.now(), b);
        let other = VirtualClock::new().unwrap().now();
        assert_eq!(overrun_ns(a, other), Err("TIME_RANGE"));
        assert_eq!(other.boundary(1, a), Err("TIME_RANGE"));
        clock.restart().unwrap();
        assert_eq!(clock.now().nanos(), 0);
        let c = clock.advance_to(before + MS).unwrap();
        assert_eq!(elapsed_ns(b, c), Err("TIME_RANGE"));
        assert_eq!(
            Deadline::at(a, b).unwrap().poll(c, false),
            Err("TIME_RANGE")
        );
    }

    #[test]
    fn same_grid_when_starting_out_of_phase_and_skip_missed_ticks() {
        let mut clock = VirtualClock::new().unwrap();
        let origin = clock.advance_to(2).unwrap();
        let first = origin.boundary(10, clock.advance_to(3).unwrap()).unwrap();
        let second = origin.boundary(10, clock.advance_to(11).unwrap()).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.nanos(), 12);
        assert_eq!(boundary_ns(2, 10, 1), Ok(2));
        assert_eq!(boundary_ns(2, 10, 12), Ok(22));
        assert_eq!(boundary_ns(2, 0, 1), Err("TIME_CONFIG"));
        assert_eq!(boundary_ns(2, 10, u64::MAX), Err("TIME_RANGE"));
        assert_eq!(next_tick_ns(2, 10, 12, 22), Ok(22));
        assert_eq!(next_tick_ns(2, 10, 12, 23), Ok(32));
        assert_eq!(next_tick_ns(2, 10, 12, 11), Err("TIME_RANGE"));
        assert_eq!(next_tick_ns(0, 1, 0, u64::MAX), Ok(u64::MAX));
        assert_eq!(next_tick_ns(0, 1, u64::MAX, u64::MAX), Err("TIME_RANGE"));
        assert_eq!(next_tick_ns(0, 1, 0, 0), Ok(1));
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn native_elapsed_and_cancellation() {
        use crate::task_group::Cancellation;
        let clock = MonotonicClock::new().unwrap();
        let token = Cancellation::new();
        let first = clock.now().unwrap();
        let wait = Deadline::after(first, MS).unwrap();
        let wall_sample = utc_now_ns();
        let outcome = clock.clone().wait_until(wait, &token).unwrap();
        assert!(matches!(outcome,Wait::Elapsed{elapsed_ns} if elapsed_ns>=MS));
        assert!(elapsed_ns(first, clock.now().unwrap()).unwrap() >= MS);
        assert!(wall_sample.is_some());
        token.cancel();
        assert_eq!(clock.wait_until(wait, &token), Ok(Wait::Cancelled));
        assert_eq!(
            MonotonicClock::new().unwrap().wait_until(wait, &token),
            Err("TIME_RANGE")
        );
    }
}
