//! Native, lossless acquisition with an independently stoppable display.
//!
//! The save path uses a bounded FIFO. The display path keeps only the latest
//! accepted frame and its one-based version. A successful return guarantees
//! that every accepted frame reached the save callback, in order.
//! A failure leaves any existing side effects in place. Hosts should publish
//! a complete recording only after this function returns successfully.

use crate::channel::{WaitError, latest, queue};
use crate::task_group::{Cancellation, TaskGroup};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

type Status = Result<(), &'static str>;

/// Record a finite batch. Returning false from the display callback detaches
/// that subscriber. The timeout applies to each enqueue, not to callback work.
pub fn record<T: Clone + Send + Sync + 'static>(
    values: Vec<T>,
    capacity: usize,
    timeout: Duration,
    save: impl FnMut(T) -> Status + Send + 'static,
    display: impl FnMut(u64, T) -> bool + Send + 'static,
) -> Status {
    record_with_cancel(
        values,
        capacity,
        timeout,
        save,
        display,
        Cancellation::new(),
    )
}

/// As [record], with an externally cancellable token. Use a fresh token per run.
pub fn record_with_cancel<T: Clone + Send + Sync + 'static>(
    values: Vec<T>,
    capacity: usize,
    timeout: Duration,
    save: impl FnMut(T) -> Status + Send + 'static,
    display: impl FnMut(u64, T) -> bool + Send + 'static,
    token: Cancellation,
) -> Status {
    produce_with_cancel(
        capacity,
        timeout,
        move |send| values.into_iter().try_for_each(send),
        save,
        display,
        token,
    )
}

/// Stream frames as they become available. Propagate a failed send immediately
/// with `send(frame)?`. A producer can return its own diagnostic on failure.
pub fn produce<T: Clone + Send + Sync + 'static>(
    capacity: usize,
    timeout: Duration,
    producer: impl FnOnce(&mut dyn FnMut(T) -> Status) -> Status + Send + 'static,
    save: impl FnMut(T) -> Status + Send + 'static,
    display: impl FnMut(u64, T) -> bool + Send + 'static,
) -> Status {
    produce_with_cancel(
        capacity,
        timeout,
        producer,
        save,
        display,
        Cancellation::new(),
    )
}

/// Cancellation wakes blocked senders, receivers and display waits without
/// needing a free FIFO slot. All three workers join before the function returns.
/// Callbacks are cooperative and must bound their own blocking operations.
/// A callback can also capture a clone of the token to stop earlier.
pub fn produce_with_cancel<T: Clone + Send + Sync + 'static>(
    capacity: usize,
    timeout: Duration,
    producer: impl FnOnce(&mut dyn FnMut(T) -> Status) -> Status + Send + 'static,
    mut save: impl FnMut(T) -> Status + Send + 'static,
    mut display: impl FnMut(u64, T) -> bool + Send + 'static,
    token: Cancellation,
) -> Status {
    if token.is_cancelled() {
        return Err("CANCELLED");
    }
    let (owner, fifo) = queue::<Option<T>>(capacity).map_err(|_| "LIMIT")?;
    let (publisher, mut subscriber) = latest();
    let owner = Arc::new(owner);
    let publisher = Arc::new(publisher);
    let mut group = TaskGroup::with_token(token.clone());
    let stop_queue = Arc::clone(&owner);
    let stop_display = Arc::clone(&publisher);
    group.on_cancel(move || {
        stop_display.close();
        stop_queue.close();
    });

    // Latch the first diagnostic before cancellation wakes sibling workers.
    let failure = Arc::new(OnceLock::new());
    let saving = Arc::clone(&failure);
    let input = fifo.clone();
    let start = || -> std::io::Result<()> {
        group.spawn("save", move |stop| {
            while !stop.is_cancelled() {
                match input.receive(Duration::MAX) {
                    Ok(Some(value)) if !stop.is_cancelled() => {
                        if let Err(code) = save(value) {
                            saving.set(code).ok();
                            return Err(code.into());
                        }
                    }
                    Err(WaitError::Timeout) => continue,
                    _ => break,
                }
            }
            Ok(())
        })?;
        group.spawn("display", move |stop| {
            while !stop.is_cancelled() {
                match subscriber.receive(Duration::MAX) {
                    Ok((version, value)) if !stop.is_cancelled() => {
                        if !display(version, value) {
                            break;
                        }
                    }
                    Err(WaitError::Timeout) => continue,
                    _ => break,
                }
            }
            Ok(())
        })?;
        let producing = Arc::clone(&failure);
        let output = Arc::clone(&publisher);
        group.spawn("produce", move |stop| {
            if stop.is_cancelled() {
                return Ok(());
            }
            let mut send = |value: T| {
                if stop.is_cancelled() {
                    return Err("CANCELLED");
                }
                match fifo.send(Some(value.clone()), timeout) {
                    Ok(()) => output.publish(value).map(|_| ()).map_err(|_| "CANCELLED"),
                    Err(WaitError::Timeout) => {
                        producing.set("TIMEOUT").ok();
                        stop.cancel();
                        Err("TIMEOUT")
                    }
                    Err(_) => Err("CANCELLED"),
                }
            };
            if let Err(code) = producer(&mut send) {
                if !stop.is_cancelled() {
                    producing.set(code).ok();
                }
                return Err(code.into());
            }
            output.close();
            // Only normal completion goes through the data channel. This
            // marker is not a sample and cannot incur a spurious full timeout.
            while !stop.is_cancelled() {
                if fifo.send(None, Duration::MAX) != Err(WaitError::Timeout) {
                    break;
                }
            }
            Ok(())
        })?;
        Ok(())
    };
    if start().is_err() {
        failure.set("WORKER").ok();
        group.cancel();
    }
    let report = group.join(Duration::MAX);
    if let Some(code) = failure.get() {
        return Err(code);
    }
    if !report.panicked.is_empty() || !report.unfinished.is_empty() || report.callback_panics > 0 {
        return Err("WORKER");
    }
    if token.is_cancelled() {
        return Err("CANCELLED");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    const GUARD: Duration = Duration::from_secs(10);

    #[test]
    fn display_can_detach_without_losing_or_reordering_samples() {
        let (saved, values) = mpsc::channel();
        let (displayed, versions) = mpsc::channel();
        let input = vec![0_u64, 1, 1, 1 << 53 | 1, u64::MAX];
        record(
            input.clone(),
            1,
            GUARD,
            move |v| {
                saved.send(v).unwrap();
                Ok(())
            },
            move |version, value| {
                displayed.send((version, value)).unwrap();
                false
            },
        )
        .unwrap();
        assert_eq!(values.into_iter().collect::<Vec<_>>(), input);
        let (version, value) = versions.recv().unwrap();
        assert_eq!(input[version as usize - 1], value);
        assert!(versions.recv().is_err());
    }

    #[test]
    fn slow_display_skips_to_the_final_version() {
        let (watching, first) = mpsc::channel();
        let (saved, finished) = mpsc::channel();
        let (shown, seen) = mpsc::channel();
        produce(
            2,
            GUARD,
            move |send| {
                send(1)?;
                first.recv_timeout(GUARD).unwrap();
                (2..=100).try_for_each(send)
            },
            move |n| {
                if n == 100 {
                    saved.send(()).unwrap();
                }
                Ok(())
            },
            move |version, n| {
                shown.send((version, n)).unwrap();
                if version == 1 {
                    watching.send(()).unwrap();
                    finished.recv_timeout(GUARD).unwrap();
                }
                true
            },
        )
        .unwrap();
        // The final save can win its race with the final publication, so
        // version 99 is also possible between the first and last snapshots.
        let seen = seen.into_iter().collect::<Vec<_>>();
        assert!(seen == [(1, 1), (100, 100)] || seen == [(1, 1), (99, 99), (100, 100)]);
    }

    #[test]
    fn full_fifo_deadline_stops_the_run_and_joins_callbacks() {
        let token = Cancellation::new();
        let waiting = token.clone();
        let (cleanup, released) = mpsc::channel::<()>();
        let result = record_with_cancel(
            vec![1, 2, 3],
            1,
            Duration::ZERO,
            move |_| {
                let _hold = &cleanup;
                assert!(waiting.wait(GUARD));
                Ok(())
            },
            |_, _| true,
            token.clone(),
        );
        assert_eq!(result, Err("TIMEOUT"));
        assert!(token.is_cancelled());
        assert_eq!(released.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }

    #[test]
    fn save_failure_interrupts_a_blocked_producer() {
        let (ready, full) = mpsc::channel();
        let result = produce(
            1,
            GUARD,
            move |send| {
                send(1)?;
                send(2)?;
                ready.send(()).unwrap();
                send(3)
            },
            move |n| {
                assert_eq!(n, 1);
                full.recv_timeout(GUARD).unwrap();
                Err("WRITE_FAILED")
            },
            |_, _| true,
        );
        assert_eq!(result, Err("WRITE_FAILED"));
    }

    #[test]
    fn cancel_before_data_and_on_a_full_queue() {
        let token = Cancellation::new();
        let stop = token.clone();
        let result = produce_with_cancel::<u8>(
            1,
            GUARD,
            move |_| {
                stop.cancel();
                Ok(())
            },
            |_| panic!("no data"),
            |_, _| panic!("no display"),
            token,
        );
        assert_eq!(result, Err("CANCELLED"));

        let token = Cancellation::new();
        let stop = token.clone();
        let (ready, full) = mpsc::channel();
        let result = produce_with_cancel(
            1,
            GUARD,
            move |send| {
                send(1)?;
                send(2)?;
                ready.send(()).unwrap();
                send(3)
            },
            move |n| {
                assert_eq!(n, 1);
                full.recv_timeout(GUARD).unwrap();
                stop.cancel();
                Ok(())
            },
            |_, _| true,
            token,
        );
        assert_eq!(result, Err("CANCELLED"));
    }

    #[test]
    fn empty_input_invalid_capacity_and_panic_are_distinct() {
        for (capacity, expected) in [(0, Err("LIMIT")), (1, Ok(()))] {
            assert_eq!(
                record(
                    Vec::<i32>::new(),
                    capacity,
                    Duration::ZERO,
                    |_| panic!(),
                    |_, _| panic!()
                ),
                expected
            );
        }
        assert_eq!(
            record(vec![1], 1, GUARD, |_| panic!("save"), |_, _| true),
            Err("WORKER")
        );
        assert_eq!(
            produce::<u8>(1, GUARD, |_| Err("DAQ"), |_| Ok(()), |_, _| true),
            Err("DAQ")
        );
    }
}
