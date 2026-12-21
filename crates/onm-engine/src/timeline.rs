//! Virtual producer and single FIFO consumer. No sleeping or worker threads.
use onm_core::Pipeline;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Snapshot {
    pub(crate) latest: Vec<f64>,
    pub(crate) versions: Vec<f64>,
    pub(crate) depth: Vec<f64>,
    pub(crate) wait_ms: Vec<f64>,
}

/// Process submissions in FIFO order. The virtual clock advances by one period
/// after each acceptance, so backpressure delays all subsequent submissions.
pub(crate) fn simulate(values: &[f64], config: &Pipeline) -> Result<Snapshot, &'static str> {
    if !config.valid() {
        return Err("SYNC_CONFIG");
    }
    if values.len() > 1_000_000 {
        return Err("LIMIT");
    }
    let service = u64::from(config.service_ms);
    let capacity_work = u64::from(config.capacity) * service;
    let every = config.display_every as usize;
    let previews = if every == 0 {
        0
    } else {
        values.len().div_ceil(every)
    };
    let mut snapshot = Snapshot {
        latest: Vec::with_capacity(previews),
        versions: Vec::with_capacity(previews),
        depth: Vec::with_capacity(values.len()),
        wait_ms: Vec::with_capacity(values.len()),
    };

    // Work remaining at the next submission, including any in-service item.
    // Identical service times let us skip directly to the next acceptance.
    let mut work = 0_u64;
    for (index, &value) in values.iter().enumerate() {
        if !value.is_finite() {
            return Err("NON_FINITE");
        }
        // At exactly capacity * service one item has already been dequeued
        // and a slot is free. Waiting exactly the timeout is permitted.
        let wait = work.saturating_sub(capacity_work);
        if wait > u64::from(config.timeout_ms) {
            return Err("TIMEOUT");
        }
        work -= wait;
        // Each unfinished item ahead of this submission contributes one
        // waiting item after insertion. Instant service always leaves zero.
        let depth = if service == 0 {
            0
        } else {
            work.div_ceil(service)
        };
        snapshot.depth.push(depth as f64);
        snapshot.wait_ms.push(wait as f64);
        work = (work + service).saturating_sub(u64::from(config.period_ms));

        let version = index + 1;
        if every != 0 && (version % every == 0 || version == values.len()) {
            snapshot.latest.push(value);
            snapshot.versions.push(version as f64);
        }
    }
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Pipeline {
        Pipeline {
            capacity: 2,
            period_ms: 1,
            service_ms: 2,
            timeout_ms: 10,
            display_every: 3,
        }
    }

    #[test]
    fn preview_samples_latest_and_flushes_last_once() {
        let samples = [0., 1., 2., 3., 4., 5., 6.];
        let r = simulate(&samples[..6], &config()).unwrap();
        assert_eq!(r.latest, [2., 5.]);
        assert_eq!(r.versions, [3., 6.]);
        assert_eq!(r.depth, [0., 1., 1., 2., 2., 2.]);
        assert_eq!(r.wait_ms, [0., 0., 0., 0., 0., 1.]);
        let r = simulate(&samples, &config()).unwrap();
        assert_eq!(r.latest, [2., 5., 6.]);
        assert_eq!(r.versions, [3., 6., 7.]);
        let silent = simulate(
            &samples,
            &Pipeline {
                display_every: 0,
                ..config()
            },
        )
        .unwrap();
        assert!(silent.latest.is_empty() && silent.versions.is_empty());
        assert_eq!(silent.depth, r.depth);
        assert_eq!(silent.wait_ms, r.wait_ms);
    }

    #[test]
    fn inclusive_deadline_and_delayed_producer() {
        let mut c = Pipeline {
            capacity: 1,
            service_ms: 10,
            timeout_ms: 8,
            ..config()
        };
        assert_eq!(simulate(&[0.; 3], &c).unwrap().wait_ms, [0., 0., 8.]);
        assert_eq!(simulate(&[0.; 4], &c), Err("TIMEOUT"));
        c.timeout_ms = 9;
        let s = simulate(&[0.; 5], &c).unwrap();
        assert_eq!(s.wait_ms, [0., 0., 8., 9., 9.]);
        assert_eq!(s.depth, [0., 1., 1., 1., 1.]);
        c.timeout_ms = 0;
        assert_eq!(simulate(&[0.; 3], &c), Err("TIMEOUT"));
        c.period_ms = 5;
        assert_eq!(simulate(&[0.; 3], &c).unwrap().depth, [0., 1., 1.]);
    }

    #[test]
    fn idle_and_instant_consumers() {
        for service_ms in [0, 1, 2] {
            let c = Pipeline {
                period_ms: 2,
                service_ms,
                timeout_ms: 0,
                display_every: 1,
                ..config()
            };
            let r = simulate(&[0., -1., 3.], &c).unwrap();
            assert_eq!(r.depth, [0.; 3]);
            assert_eq!(r.wait_ms, [0.; 3]);
            assert_eq!(r.versions, [1., 2., 3.]);
            assert_eq!(r.latest, [0., -1., 3.]);
        }
    }

    #[test]
    fn validated_bounds_and_wide_workload_clock() {
        assert_eq!(simulate(&[], &config()).unwrap(), Snapshot::default());
        assert_eq!(
            simulate(
                &[],
                &Pipeline {
                    capacity: 0,
                    ..config()
                }
            ),
            Err("SYNC_CONFIG")
        );
        assert_eq!(simulate(&[f64::NAN], &config()), Err("NON_FINITE"));
        assert_eq!(simulate(&vec![0.; 1_000_001], &config()), Err("LIMIT"));
        let c = Pipeline {
            period_ms: 60_000,
            service_ms: 60_000,
            display_every: 0,
            ..config()
        };
        let r = simulate(&vec![0.; 80_000], &c).unwrap();
        assert!(r.depth.iter().chain(&r.wait_ms).all(|n| *n == 0.));
    }
}
