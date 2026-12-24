//! CTL-013. Native, best-effort callbacks on a phase-locked grid.
//! Times are nanoseconds relative to a single monotonic origin per run.
use crate::{
    clock::{Deadline, MonotonicClock, Wait, boundary_ns},
    task_group::Cancellation,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionPlan {
    pub period_us: u32,
    pub phase_us: u32,
    pub iterations: u32,
    /// Set only to request a guaranteed schedule. Native runs reject it.
    pub strict: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionSample {
    pub target_ns: u64,
    pub start_ns: u64,
    pub finish_ns: u64,
    pub deadline_ns: u64,
    pub overrun_ns: u64,
    /// Number of grid starts bypassed before the next scheduled target.
    pub skipped: u64,
}

// Unlike a periodic wait, a region has a fixed deadline even after a late
// wakeup. A finish on that deadline is on time. Once overdue, never catch up
// by dispatching immediately, even when the finish falls on a later grid tick.
fn record(
    target_ns: u64,
    period: u64,
    start_ns: u64,
    finish_ns: u64,
) -> Result<(RegionSample, u64), &'static str> {
    if start_ns < target_ns || finish_ns < start_ns || period == 0 {
        return Err("TIME_RANGE");
    }
    let deadline_ns = target_ns.checked_add(period).ok_or("TIME_RANGE")?;
    let overrun_ns = finish_ns.saturating_sub(deadline_ns);
    let next = if overrun_ns == 0 {
        deadline_ns
    } else {
        boundary_ns(target_ns, period, finish_ns)?
    };
    Ok((
        RegionSample {
            target_ns,
            start_ns,
            finish_ns,
            deadline_ns,
            overrun_ns,
            skipped: (next - deadline_ns) / period,
        },
        next,
    ))
}

/// Run serially on the caller's thread. Phase is relative to the run origin,
/// not to the previous callback. Indices count callbacks, starting at zero.
/// Cancellation interrupts waits. Active work must cooperate with the token
/// itself. Failure or cancellation discards any partial trace.
pub fn run_region(
    plan: RegionPlan,
    stop: &Cancellation,
    mut work: impl FnMut(usize) -> Result<(), &'static str>,
) -> Result<Vec<RegionSample>, &'static str> {
    if plan.strict {
        return Err("UNSUPPORTED");
    }
    if !(1..=60_000_000).contains(&plan.period_us)
        || plan.phase_us >= plan.period_us
        || !(1..=10_000).contains(&plan.iterations)
    {
        return Err("ARGUMENT");
    }
    let period = u64::from(plan.period_us) * 1000;
    let mut target = u64::from(plan.phase_us) * 1000;
    let mut trace = Vec::with_capacity(plan.iterations as usize);
    let clock = MonotonicClock::new()?;
    for index in 0..plan.iterations as usize {
        let due = Deadline::after(clock.origin(), target)?;
        match clock.wait_until(due, stop)? {
            Wait::Elapsed { .. } => {}
            Wait::Cancelled => return Err("CANCELLED"),
            Wait::Pending { .. } => return Err("WORKER"),
        }
        if stop.is_cancelled() {
            return Err("CANCELLED");
        }
        let start = clock.now()?.nanos();
        work(index)?;
        let finish = clock.now()?.nanos();
        if stop.is_cancelled() {
            return Err("CANCELLED");
        }
        let (row, next) = record(target, period, start, finish)?;
        trace.push(row);
        target = next;
    }
    Ok(trace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_survives_exact_finish_overrun_and_late_wake() {
        let (first, next) = record(3, 10, 4, 13).unwrap();
        assert_eq!(
            (first.deadline_ns, first.overrun_ns, first.skipped, next),
            (13, 0, 0, 13)
        );
        let (late, next) = record(next, 10, 14, 24).unwrap();
        assert_eq!(
            (late.deadline_ns, late.overrun_ns, late.skipped, next),
            (23, 1, 1, 33)
        );
        let (delayed, next) = record(next, 10, 62, 63).unwrap();
        assert_eq!(
            (
                delayed.deadline_ns,
                delayed.overrun_ns,
                delayed.skipped,
                next
            ),
            (43, 20, 3, 73)
        );
        let (early, next) = record(next, 10, 73, 75).unwrap();
        assert_eq!(
            (early.deadline_ns, early.overrun_ns, early.skipped, next),
            (83, 0, 0, 83)
        );
    }

    #[test]
    fn invalid_timestamps_and_overflow_are_diagnosed() {
        assert_eq!(record(5, 10, 4, 7), Err("TIME_RANGE"));
        assert_eq!(record(5, 10, 7, 6), Err("TIME_RANGE"));
        assert_eq!(record(1, u64::MAX, 1, 1), Err("TIME_RANGE"));
        assert_eq!(record(1, 10, 1, u64::MAX), Err("TIME_RANGE"));
    }

    #[test]
    fn stop_on_last_callback_discards_trace() {
        let plan = RegionPlan {
            period_us: 1,
            phase_us: 0,
            iterations: 1,
            strict: false,
        };
        let stop = Cancellation::new();
        let mut seen = Vec::new();
        let result = run_region(plan, &stop, |i| {
            seen.push(i);
            stop.cancel();
            Ok(())
        });
        assert_eq!(seen, [0]);
        assert_eq!(result, Err("CANCELLED"));
    }
}
