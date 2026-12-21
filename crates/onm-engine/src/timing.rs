//! Deterministic periodic execution and interval statistics.
//! The graph takes whole microseconds. Native timestamps remain in nanoseconds.
use crate::clock::{boundary_ns, next_tick_ns};
use onm_core::{Periodic, WaitMode};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Each entry belongs to an adjacent pair. A reversed pair stays in place.
    pub intervals: Vec<Option<u64>>,
    /// Observed interval minus the target period, in nanoseconds.
    pub jitter: Vec<Option<i128>>,
    /// Largest absolute deviation, or no measurement if every pair is invalid.
    pub max_jitter: Option<u64>,
}

/// Analyze starts in observation order on a single monotonic clock.
/// A duplicate start has a valid interval of zero.
pub fn analyze_ns(starts: &[u64], period_ns: u64) -> Result<Stats, &'static str> {
    if period_ns == 0 {
        return Err("TIME_CONFIG");
    }
    let pairs = starts.len().saturating_sub(1);
    let mut stats = Stats {
        intervals: Vec::with_capacity(pairs),
        jitter: Vec::with_capacity(pairs),
        max_jitter: None,
    };
    for pair in starts.windows(2) {
        let interval = pair[1].checked_sub(pair[0]);
        stats.intervals.push(interval);
        stats
            .jitter
            .push(interval.map(|dt| i128::from(dt) - i128::from(period_ns)));
        if let Some(dt) = interval {
            stats.max_jitter = stats.max_jitter.max(Some(dt.abs_diff(period_ns)));
        }
    }
    Ok(stats)
}

/// Per-iteration and per-interval outputs of one virtual loop, in microseconds
/// except for the number of skipped ticks.
#[derive(Debug, Default, PartialEq)]
pub struct Snapshot {
    pub starts: Vec<f64>,
    pub intervals: Vec<f64>,
    pub jitter: Vec<f64>,
    pub overrun: Vec<f64>,
    pub skipped: Vec<f64>,
    /// One absolute maximum, or an empty array for fewer than two starts.
    pub max_jitter: Vec<f64>,
}

const NS_PER_US: u64 = 1_000;

fn micros(ns: u64) -> f64 {
    // Every input, scheduled time and difference is integral in microseconds.
    // Divide before casting so long runs do not lose precision in f64.
    (ns / NS_PER_US) as f64
}

/// Start the first iteration at the configured offset. Relative waits follow
/// completion. Boundary waits stay on the zero-origin grid and skip past ticks.
/// The last iteration can miss a deadline but creates no extra start sample.
pub fn simulate(work_us: &[f64], config: &Periodic) -> Result<Snapshot, &'static str> {
    if !config.valid() {
        return Err("TIME_CONFIG");
    }
    let count = work_us.len();
    if count > 100_000 {
        return Err("LIMIT");
    }
    let period = u64::from(config.period_us) * NS_PER_US;
    let mut start = u64::from(config.offset_us) * NS_PER_US;
    let pairs = count.saturating_sub(1);
    let mut output = Snapshot {
        starts: Vec::with_capacity(count),
        intervals: Vec::with_capacity(pairs),
        jitter: Vec::with_capacity(pairs),
        overrun: Vec::with_capacity(count),
        skipped: Vec::with_capacity(count),
        max_jitter: Vec::with_capacity(1),
    };
    let mut max = 0;
    for (i, &us) in work_us.iter().enumerate() {
        if !(0.0..=60_000_000.0).contains(&us) || us.fract() != 0.0 {
            return Err("TIME_RANGE");
        }
        let finish = start
            .checked_add(us as u64 * NS_PER_US)
            .ok_or("TIME_RANGE")?;
        let (deadline, next, skipped) = match config.mode {
            WaitMode::Relative => (
                start.checked_add(period).ok_or("TIME_RANGE")?,
                finish.checked_add(period).ok_or("TIME_RANGE")?,
                0,
            ),
            WaitMode::Boundary => {
                let deadline = boundary_ns(0, period, start)?;
                let next = next_tick_ns(0, period, start, finish)?;
                (deadline, next, (next - deadline) / period)
            }
        };
        output.starts.push(micros(start));
        output.overrun.push(micros(finish.saturating_sub(deadline)));
        output.skipped.push(skipped as f64);
        if i < pairs {
            let dt = next - start;
            output.intervals.push(micros(dt));
            output.jitter.push(micros(dt) - micros(period));
            max = max.max(dt.abs_diff(period));
        }
        start = next;
    }
    if pairs > 0 {
        output.max_jitter.push(micros(max));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(mode: WaitMode) -> Periodic {
        Periodic {
            mode,
            period_us: 10,
            offset_us: 3,
        }
    }

    #[test]
    fn reversed_pairs_are_local_and_zero_is_measured() {
        let stats = analyze_ns(&[0, 10, 9, 20], 10).unwrap();
        assert_eq!(stats.intervals, [Some(10), None, Some(11)]);
        assert_eq!(stats.jitter, [Some(0), None, Some(1)]);
        assert_eq!(stats.max_jitter, Some(1));
        assert_eq!(analyze_ns(&[0, 0, 1], 10).unwrap().max_jitter, Some(10));
        assert_eq!(analyze_ns(&[0, 10, 20], 10).unwrap().max_jitter, Some(0));
        assert_eq!(analyze_ns(&[3, 2, 1], 10).unwrap().max_jitter, None);
        for starts in [&[][..], &[0]] {
            assert_eq!(analyze_ns(starts, 1).unwrap(), Stats::default());
        }
        assert_eq!(analyze_ns(&[], 0), Err("TIME_CONFIG"));
    }

    #[test]
    fn full_width_deltas_preserve_sign() {
        let stats = analyze_ns(&[0, u64::MAX], 1).unwrap();
        assert_eq!(stats.max_jitter, Some(u64::MAX - 1));
        assert_eq!(stats.jitter, [Some(i128::from(u64::MAX - 1))]);
        let stats = analyze_ns(&[1, 1], u64::MAX).unwrap();
        assert_eq!(stats.jitter, [Some(-i128::from(u64::MAX))]);
        assert_eq!(stats.max_jitter, Some(u64::MAX));
    }

    #[test]
    fn relative_waits_accumulate_work_and_measure_last_overrun() {
        let s = simulate(&[2., 0., 20., 11.], &config(WaitMode::Relative)).unwrap();
        assert_eq!(s.starts, [3., 15., 25., 55.]);
        assert_eq!(s.intervals, [12., 10., 30.]);
        assert_eq!(s.jitter, [2., 0., 20.]);
        assert_eq!(s.overrun, [0., 0., 10., 1.]);
        assert_eq!(s.skipped, [0.; 4]);
        assert_eq!(s.max_jitter, [20.]);
    }

    #[test]
    fn boundary_waits_never_replay_missed_iterations() {
        let s = simulate(&[7., 0., 20., 21., 10.], &config(WaitMode::Boundary)).unwrap();
        assert_eq!(s.starts, [3., 10., 20., 40., 70.]);
        assert_eq!(s.intervals, [7., 10., 20., 30.]);
        assert_eq!(s.jitter, [-3., 0., 10., 20.]);
        assert_eq!(s.overrun, [0., 0., 10., 11., 0.]);
        assert_eq!(s.skipped, [0., 0., 1., 2., 0.]);
        assert_eq!(s.max_jitter, [20.]);
    }

    #[test]
    fn short_inputs_and_invalid_durations() {
        let mut c = config(WaitMode::Boundary);
        assert_eq!(simulate(&[], &c).unwrap(), Snapshot::default());
        let one = simulate(&[8.], &c).unwrap();
        assert_eq!(one.starts, [3.]);
        assert_eq!(one.overrun, [1.]);
        assert_eq!(one.skipped, [1.]);
        assert!(one.max_jitter.is_empty() && one.intervals.is_empty() && one.jitter.is_empty());
        for invalid in [-1., 0.25, f64::NAN, f64::INFINITY, 60_000_001.] {
            assert_eq!(simulate(&[0., invalid], &c), Err("TIME_RANGE"));
        }
        assert_eq!(simulate(&vec![0.; 100_001], &c), Err("LIMIT"));
        c.period_us = 0;
        assert_eq!(simulate(&[], &c), Err("TIME_CONFIG"));
    }

    #[test]
    fn large_virtual_runs_stay_exact() {
        let c = config(WaitMode::Relative);
        let s = simulate(&vec![60_000_000.; 100_000], &c).unwrap();
        assert_eq!(s.starts[99_999], 3. + 99_999. * 60_000_010.);
        assert_eq!(s.max_jitter, [60_000_000.]);
    }
}
