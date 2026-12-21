//! Native periodic workers on one monotonic time axis. The timestamps are
//! software observations, not guarantees of OS wakeup or device precision.
//! Use the timing module instead for reproducible virtual-clock experiments.
use crate::{
    clock::{Deadline, MonotonicClock, Wait, boundary_ns, next_tick_ns},
    gates::Barrier,
    task_group::{Cancellation, TaskGroup},
};
use onm_core::WaitMode;
use std::{
    sync::{Arc, OnceLock},
    time::Duration,
};

/// Each element in work_us requests one iteration. Both the initial offset
/// and any period boundaries refer to the same zero across all workers.
#[derive(Debug, Clone)]
pub struct Plan {
    pub mode: WaitMode,
    pub period_us: u32,
    pub offset_us: u32,
    pub work_us: Vec<u32>,
}

impl Plan {
    fn valid(&self) -> bool {
        (1..=60_000_000).contains(&self.period_us)
            && self.offset_us <= 60_000_000
            && (1..=10_000).contains(&self.work_us.len())
            && self.work_us.iter().all(|&us| us <= 60_000_000)
    }
}

/// One row per completed callback. Deadlines are the first grid boundary
/// strictly after each start, or start + period in relative mode. Skipped
/// counts the boundaries crossed during work, excluding an exact finish.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub starts_ns: Vec<u64>,
    pub finishes_ns: Vec<u64>,
    pub deadlines_ns: Vec<u64>,
    pub skipped: Vec<u64>,
}

type Result<T> = std::result::Result<T, &'static str>;

fn worker(
    clock: &MonotonicClock,
    plan: Plan,
    stop: &Cancellation,
    work: impl Fn(usize, u32) -> Result<()>,
) -> Result<Trace> {
    let period = u64::from(plan.period_us) * 1000;
    let mut target = u64::from(plan.offset_us) * 1000;
    let n = plan.work_us.len();
    let mut trace = Trace {
        starts_ns: Vec::with_capacity(n),
        finishes_ns: Vec::with_capacity(n),
        deadlines_ns: Vec::with_capacity(n),
        skipped: Vec::with_capacity(n),
    };
    for (cycle, us) in plan.work_us.into_iter().enumerate() {
        let due = Deadline::after(clock.origin(), target)?;
        match clock.wait_until(due, stop)? {
            Wait::Elapsed { .. } => {}
            Wait::Cancelled => return Err("CANCELLED"),
            Wait::Pending { .. } => return Err("WORKER"),
        }
        let start = clock.now()?.nanos();
        let deadline = match plan.mode {
            WaitMode::Relative => start.checked_add(period).ok_or("TIME_RANGE")?,
            WaitMode::Boundary => boundary_ns(0, period, start)?,
        };
        work(cycle, us)?;
        let finish = clock.now()?.nanos();
        target = match plan.mode {
            WaitMode::Relative => finish.checked_add(period).ok_or("TIME_RANGE")?,
            WaitMode::Boundary => next_tick_ns(0, period, start, finish)?,
        };
        let skipped = match plan.mode {
            WaitMode::Relative => 0,
            WaitMode::Boundary => (target - deadline) / period,
        };
        trace.starts_ns.push(start);
        trace.finishes_ns.push(finish);
        trace.deadlines_ns.push(deadline);
        trace.skipped.push(skipped);
    }
    Ok(trace)
}

/// Run one native worker per plan. Model work by an interruptible wait.
pub fn run(plans: Vec<Plan>, stop: Cancellation) -> Result<Vec<Trace>> {
    run_with(plans, stop, |_, _, us, token| {
        if us > 0 && token.wait(Duration::from_micros(us.into())) {
            return Err("CANCELLED");
        }
        Ok(())
    })
}

/// The callback receives the zero-based worker and iteration indices,
/// work_us for this iteration and the shared cancellation token. Work
/// replaces the simulated delay. Callbacks must bound their own blocking
/// operations or cooperate with cancellation. All threads join before return.
/// Traces preserve plan order even if workers finish in a different order.
pub fn run_with(
    plans: Vec<Plan>,
    stop: Cancellation,
    work: impl Fn(usize, usize, u32, &Cancellation) -> Result<()> + Send + Sync + 'static,
) -> Result<Vec<Trace>> {
    if !(1..=16).contains(&plans.len()) || !plans.iter().all(Plan::valid) {
        return Err("TIME_CONFIG");
    }
    if stop.is_cancelled() {
        return Err("CANCELLED");
    }
    let mut group = TaskGroup::with_token(stop.clone());
    let gate = Arc::new(Barrier::new(plans.len()).map_err(|_| "TIME_CONFIG")?);
    let close = Arc::clone(&gate);
    group.on_cancel(move || close.close());
    let epoch = Arc::new(OnceLock::new());
    let callback = Arc::new(work);
    let failure = Arc::new(OnceLock::new());
    let mut results = Vec::with_capacity(plans.len());
    for (lane, plan) in plans.into_iter().enumerate() {
        let gate = Arc::clone(&gate);
        let epoch = Arc::clone(&epoch);
        let callback = Arc::clone(&callback);
        let error = Arc::clone(&failure);
        let slot = Arc::new(OnceLock::new());
        results.push(Arc::clone(&slot));
        let spawn = group.spawn(format!("periodic-{lane}"), move |token| {
            if gate.wait(0, Duration::from_secs(60)).is_err() {
                if !token.is_cancelled() {
                    error.set("WORKER").ok();
                }
                return Err("startup".into());
            }
            let clock = epoch.get_or_init(MonotonicClock::new);
            let result = clock.as_ref().map_err(|&code| code).and_then(|clock| {
                worker(clock, plan, &token, |cycle, us| {
                    callback(lane, cycle, us, &token)
                })
            });
            match result {
                Ok(trace) => {
                    slot.set(trace).ok();
                    Ok(())
                }
                Err(code) => {
                    if !token.is_cancelled() {
                        error.set(code).ok();
                    }
                    Err(code.to_string())
                }
            }
        });
        if spawn.is_err() {
            failure.set("WORKER").ok();
            group.cancel();
            break;
        }
    }
    let report = group.join(Duration::MAX);
    if !report.panicked.is_empty() || !report.unfinished.is_empty() || report.callback_panics != 0 {
        return Err("WORKER");
    }
    if let Some(&code) = failure.get() {
        return Err(code);
    }
    if stop.is_cancelled() {
        return Err("CANCELLED");
    }
    results
        .into_iter()
        .map(|slot| {
            Arc::into_inner(slot)
                .and_then(OnceLock::into_inner)
                .ok_or("WORKER")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, thread};

    fn plan(mode: WaitMode) -> Plan {
        Plan {
            mode,
            period_us: 1000,
            offset_us: 300,
            work_us: vec![3000, 0, 50],
        }
    }

    #[test]
    fn shared_epoch_boundary_and_relative_deadlines() {
        let plans = vec![plan(WaitMode::Boundary), plan(WaitMode::Relative)];
        let traces = run(plans.clone(), Cancellation::new()).unwrap();
        assert_eq!(traces.len(), plans.len());
        for (trace, plan) in traces.iter().zip(plans) {
            let n = plan.work_us.len();
            let period = u64::from(plan.period_us) * 1000;
            assert_eq!(trace.starts_ns.len(), n);
            assert_eq!(trace.deadlines_ns.len(), n);
            assert_eq!(trace.skipped.len(), n);
            assert_eq!(trace.finishes_ns.len(), n);
            let mut target = u64::from(plan.offset_us) * 1000;
            for i in 0..n {
                let start = trace.starts_ns[i];
                let finish = trace.finishes_ns[i];
                assert!(start >= target);
                assert!(finish >= start + u64::from(plan.work_us[i]) * 1000);
                let due = trace.deadlines_ns[i];
                match plan.mode {
                    WaitMode::Boundary => {
                        assert_eq!(due, (start / period + 1) * period);
                        let missed = finish.saturating_sub(due).div_ceil(period);
                        assert_eq!(trace.skipped[i], missed);
                        target = due + period * missed;
                    }
                    WaitMode::Relative => {
                        assert_eq!(due, start + period);
                        assert_eq!(trace.skipped[i], 0);
                        target = finish + period;
                    }
                }
            }
        }
        assert!(traces[0].skipped[0] >= 2);
    }

    #[test]
    fn callback_failure_interrupts_and_joins_peer() {
        let gate = Barrier::new(2).unwrap();
        let (tx, rx) = mpsc::channel();
        let token = Cancellation::new();
        let err = run_with(
            vec![plan(WaitMode::Relative); 2],
            token.clone(),
            move |lane, i, us, t| {
                assert_eq!((i, us), (0, 3000));
                gate.wait(0, Duration::from_secs(10)).unwrap();
                if lane == 0 {
                    return Err("IO");
                }
                assert!(t.wait(Duration::from_secs(10)));
                tx.send(()).unwrap();
                Ok(())
            },
        );
        assert_eq!(err, Err("IO"));
        assert!(token.is_cancelled());
        rx.try_recv().unwrap();
    }

    #[test]
    fn external_cancellation_aborts_wait() {
        let token = Cancellation::new();
        let stop = token.clone();
        let (tx, rx) = mpsc::channel();
        let mut slow = plan(WaitMode::Relative);
        slow.period_us = 60_000_000;
        let join = thread::spawn(move || {
            run_with(vec![slow], stop, move |_, i, _, _| {
                tx.send(i).unwrap();
                Ok(())
            })
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), 0);
        token.cancel();
        assert_eq!(join.join().unwrap(), Err("CANCELLED"));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn preflight_and_panic() {
        let p = plan(WaitMode::Boundary);
        let mut bad = p.clone();
        bad.period_us = 0;
        for plans in [vec![], vec![p.clone(); 17], vec![p.clone(), bad]] {
            assert_eq!(
                run_with(plans, Cancellation::new(), |_, _, _, _| panic!(
                    "unexpected callback"
                )),
                Err("TIME_CONFIG")
            );
        }
        let token = Cancellation::new();
        token.cancel();
        assert_eq!(run(vec![p.clone()], token), Err("CANCELLED"));
        assert_eq!(
            run_with(vec![p], Cancellation::new(), |_, _, _, _| panic!("test")),
            Err("WORKER")
        );
    }
}
