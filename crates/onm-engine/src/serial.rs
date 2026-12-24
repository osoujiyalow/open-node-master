//! Native non-reentrant calls. Clone the same scheduler for all callers.
//! Submission reserves FIFO order; run each ticket on an available worker
//! or cancel/drop it. The scheduler cannot detect waits outside this API
//! (for example a callback joining another thread that needs its lane).
use onm_core::GraphRef;
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Condvar, Mutex, MutexGuard},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerialError {
    EmptyId,
    TicketExhausted,
    Cancelled,
    WouldDeadlock,
}

#[derive(Clone, Debug, Default)]
pub struct SerialCalls(Arc<Shared>);

#[derive(Debug, Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct State {
    last: u64,
    lanes: BTreeMap<GraphRef, Lane>,
}

#[derive(Debug, Default)]
struct Lane {
    running: bool,
    queued: BTreeSet<u64>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Clone, Debug)]
pub struct CallCancel {
    shared: Arc<Shared>,
    key: GraphRef,
    ticket: u64,
}

#[derive(Debug)]
#[must_use = "dropping a pending call cancels its reservation"]
pub struct PendingCall {
    cancel: CallCancel,
}

impl SerialCalls {
    /// Allocate a scheduler-wide ticket starting at one. Never wrap or reuse.
    pub fn submit(&self, key: GraphRef) -> Result<PendingCall, SerialError> {
        if key.id.trim().is_empty() {
            return Err(SerialError::EmptyId);
        }
        let mut state = self.0.lock();
        let ticket = state
            .last
            .checked_add(1)
            .ok_or(SerialError::TicketExhausted)?;
        state.last = ticket;
        state
            .lanes
            .entry(key.clone())
            .or_default()
            .queued
            .insert(ticket);
        Ok(PendingCall {
            cancel: CallCancel {
                shared: self.0.clone(),
                key,
                ticket,
            },
        })
    }
}

impl CallCancel {
    /// True exactly once if cancellation wins the race with starting.
    pub fn cancel(&self) -> bool {
        let mut state = self.shared.lock();
        let Some(lane) = state.lanes.get_mut(&self.key) else {
            return false;
        };
        if !lane.queued.remove(&self.ticket) {
            return false;
        }
        if !lane.running && lane.queued.is_empty() {
            state.lanes.remove(&self.key);
        }
        // Wake both the cancelled worker and any newly eligible successor.
        self.shared.changed.notify_all();
        true
    }
}

impl Drop for PendingCall {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

thread_local! {
    static IN_CALL: Cell<bool> = const { Cell::new(false) };
}

struct Running<'a> {
    call: &'a CallCancel,
    nested: bool,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        IN_CALL.set(self.nested);
        let mut state = self.call.shared.lock();
        let lane = state.lanes.get_mut(&self.call.key).expect("running lane");
        lane.running = false;
        if lane.queued.is_empty() {
            state.lanes.remove(&self.call.key);
        }
        self.call.shared.changed.notify_all();
    }
}

impl PendingCall {
    /// Invoke the reserved ID and version with the ticket as correlation ID.
    /// Admission failures and execution diagnostics are returned separately.
    pub fn invoke(
        self,
        defs: &[onm_core::Subgraph],
        args: &[onm_core::Value],
        jobs: usize,
    ) -> Result<Result<crate::CallResult, onm_core::Diagnostic>, SerialError> {
        let key = self.cancel.key.clone();
        let ticket = self.ticket();
        self.run(|| crate::invoke_subgraph(defs, &key, args, ticket, jobs))
    }

    pub fn ticket(&self) -> u64 {
        self.cancel.ticket
    }

    pub fn cancel_handle(&self) -> CallCancel {
        self.cancel.clone()
    }

    /// Block for earlier tickets, then run the callback without a mutex.
    /// Nested callbacks may enter ready lanes but may never block, even in
    /// another scheduler. This prevents direct recursion and cyclic waits.
    /// Do all required cleanup inside the callback, before returning a result.
    pub fn run<T>(self, f: impl FnOnce() -> T) -> Result<T, SerialError> {
        let nested = IN_CALL.get();
        let call = &self.cancel;
        let mut state = call.shared.lock();
        loop {
            let lane = state
                .lanes
                .get_mut(&call.key)
                .filter(|l| l.queued.contains(&call.ticket))
                .ok_or(SerialError::Cancelled)?;
            if !lane.running && lane.queued.first() == Some(&call.ticket) {
                lane.queued.pop_first();
                lane.running = true;
                break;
            }
            if nested {
                return Err(SerialError::WouldDeadlock);
            }
            state = call
                .shared
                .changed
                .wait(state)
                .unwrap_or_else(|e| e.into_inner());
        }
        drop(state);
        IN_CALL.set(true);
        let _running = Running { call, nested };
        Ok(f())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{panic::catch_unwind, sync::Barrier, thread};

    fn key(version: u32) -> GraphRef {
        GraphRef {
            id: "計測".into(),
            version,
        }
    }

    #[test]
    fn fifo_survives_cancellation_failure_and_drop() {
        let calls = SerialCalls::default();
        let a = calls.submit(key(1)).unwrap();
        let b = calls.clone().submit(key(1)).unwrap();
        let c = calls.submit(key(1)).unwrap();
        assert_eq!([a.ticket(), b.ticket(), c.ticket()], [1, 2, 3]);
        let cancel = b.cancel_handle();
        let active = a.cancel_handle();
        let log = Mutex::new(Vec::new());
        thread::scope(|s| {
            let last = s.spawn(|| c.run(|| log.lock().unwrap().push("C")));
            let middle = s.spawn(|| b.run(|| log.lock().unwrap().push("B")));
            let result = a.run(|| {
                log.lock().unwrap().push("A");
                assert!(!active.cancel());
                assert!(cancel.clone().cancel());
                assert!(!cancel.cancel());
                assert_eq!(middle.join().unwrap(), Err(SerialError::Cancelled));
                log.lock().unwrap().push("cleanup");
                Err::<(), _>("failed")
            });
            assert_eq!(result, Ok(Err("failed")));
            assert_eq!(last.join().unwrap(), Ok(()));
        });
        assert_eq!(log.into_inner().unwrap(), ["A", "cleanup", "C"]);
        let next = calls.submit(key(1)).unwrap();
        let after = calls.submit(key(1)).unwrap();
        drop(next);
        assert_eq!(after.run(|| 42), Ok(42));
        assert!(calls.0.lock().lanes.is_empty());
    }

    #[test]
    fn panic_releases_lane_and_nested_calls_never_wait() {
        let calls = SerialCalls::default();
        let a = calls.submit(key(1)).unwrap();
        let b = calls.submit(key(1)).unwrap();
        let result = catch_unwind(|| {
            a.run(|| {
                let other = calls.submit(key(2)).unwrap();
                assert_eq!(other.run(|| 2), Ok(2));
                let recursive = calls.submit(key(1)).unwrap();
                assert_eq!(recursive.run(|| ()), Err(SerialError::WouldDeadlock));
                panic!("callback failed");
            })
        });
        assert!(result.is_err());
        assert_eq!(b.run(|| 3), Ok(3));
        assert!(calls.0.lock().lanes.is_empty());
    }

    #[test]
    fn opposing_nested_calls_reject_blocking_in_both_threads() {
        let calls = SerialCalls::default();
        let barrier = Barrier::new(2);
        thread::scope(|s| {
            for version in [1, 2] {
                let call = calls.submit(key(version)).unwrap();
                let (barrier, calls) = (&barrier, &calls);
                s.spawn(move || {
                    let result = call.run(|| {
                        barrier.wait();
                        let inner = calls.submit(key(3 - version)).unwrap().run(|| ());
                        barrier.wait();
                        inner
                    });
                    assert_eq!(result, Ok(Err(SerialError::WouldDeadlock)));
                });
            }
        });
        assert!(calls.0.lock().lanes.is_empty());
    }
}
