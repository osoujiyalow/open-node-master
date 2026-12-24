//! CTL-013. Check the observed monotonic timeline, independent of OS wakeup precision.
#![forbid(unsafe_code)]
#![cfg(not(target_family = "wasm"))]

use onm_engine::{
    task_group::Cancellation,
    timed_region::{RegionPlan, run_region},
};
use std::{thread, time::Duration};

fn plan() -> RegionPlan {
    RegionPlan {
        period_us: 2_000,
        phase_us: 375,
        iterations: 4,
        strict: false,
    }
}

#[test]
fn phase_survives_overrun_and_the_next_target_is_a_future_boundary() {
    let p = plan();
    let period = u64::from(p.period_us) * 1_000;
    let phase = u64::from(p.phase_us) * 1_000;
    let mut seen = Vec::new();
    let rows = run_region(p, &Cancellation::new(), |i| {
        seen.push(i);
        if i == 0 {
            thread::sleep(Duration::from_millis(7));
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(seen, [0, 1, 2, 3]);
    assert_eq!(rows.len(), seen.len());
    assert!(rows[0].overrun_ns > 0);
    assert!(rows[0].skipped >= 3);
    let mut target = phase;
    for row in rows {
        assert_eq!(row.target_ns, target);
        assert_eq!(target % period, phase);
        assert!(row.start_ns >= target);
        assert!(row.finish_ns >= row.start_ns);
        assert_eq!(row.deadline_ns, target + period);
        assert_eq!(
            row.overrun_ns,
            row.finish_ns.saturating_sub(row.deadline_ns)
        );
        // The deadline itself is still usable on exact completion. A late
        // finish must instead advance strictly past the observed finish.
        let skipped = if row.finish_ns <= row.deadline_ns {
            0
        } else {
            (row.finish_ns - row.deadline_ns) / period + 1
        };
        assert_eq!(row.skipped, skipped);
        target = row.deadline_ns + skipped * period;
        if row.overrun_ns > 0 {
            assert!(target > row.finish_ns);
        }
    }
}

#[test]
fn strict_and_invalid_plans_never_start_work() {
    for (p, expected) in [
        (
            RegionPlan {
                period_us: 60_000_001,
                ..plan()
            },
            "ARGUMENT",
        ),
        (
            RegionPlan {
                iterations: 10_001,
                ..plan()
            },
            "ARGUMENT",
        ),
        (
            RegionPlan {
                strict: true,
                ..plan()
            },
            "UNSUPPORTED",
        ),
        (
            RegionPlan {
                period_us: 0,
                phase_us: 0,
                ..plan()
            },
            "ARGUMENT",
        ),
        (
            RegionPlan {
                iterations: 0,
                ..plan()
            },
            "ARGUMENT",
        ),
        (
            RegionPlan {
                phase_us: 2_000,
                ..plan()
            },
            "ARGUMENT",
        ),
        (
            RegionPlan {
                phase_us: 2_001,
                ..plan()
            },
            "ARGUMENT",
        ),
    ] {
        let outcome = run_region(p, &Cancellation::new(), |_| panic!("invalid plan started"));
        assert_eq!(outcome.err(), Some(expected));
    }
}

#[test]
fn stop_before_or_during_a_callback_blocks_all_later_iterations() {
    let stop = Cancellation::new();
    stop.cancel();
    assert_eq!(
        run_region(plan(), &stop, |_| panic!("cancelled region started")).err(),
        Some("CANCELLED")
    );
    let stop = Cancellation::new();
    let peer = stop.clone();
    let mut seen = Vec::new();
    let result = run_region(
        RegionPlan {
            phase_us: 0,
            ..plan()
        },
        &stop,
        |i| {
            seen.push(i);
            peer.cancel();
            peer.cancel();
            Ok(())
        },
    );
    assert_eq!(result.err(), Some("CANCELLED"));
    assert_eq!(seen, [0]);
}

#[test]
fn callback_error_terminates_the_region_without_cancelling_other_work() {
    let token = Cancellation::new();
    let mut seen = Vec::new();
    let result = run_region(plan(), &token, |i| {
        seen.push(i);
        if i == 1 { Err("DIV_ZERO") } else { Ok(()) }
    });
    assert_eq!(result.err(), Some("DIV_ZERO"));
    assert_eq!(seen, [0, 1]);
    assert!(!token.is_cancelled());
}
