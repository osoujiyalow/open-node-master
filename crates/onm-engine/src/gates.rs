//! Native blocking gates for worker threads (SYN-010 through SYN-012).
//!
//! Share a gate by reference or through an `Arc`. Durations are a total wait
//! budget, including spurious wakes. Zero polls once. Closing a gate wakes
//! blocked workers permanently. Neither permits nor resource guards hold an
//! internal mutex while the caller runs.

use std::{
    collections::BTreeSet,
    sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock},
    time::{Duration, Instant},
};

/// Failure to enter a synchronization point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateError {
    /// Zero capacity, empty resource ID or a deadline outside the clock range.
    Invalid,
    /// The wait budget expired. A barrier propagates this to its whole round.
    Timeout,
    /// This barrier generation was explicitly cancelled.
    Cancelled,
    /// The gate has been permanently closed.
    Closed,
    /// An arrival targeted a generation other than the current one.
    StaleGeneration,
}

fn deadline(timeout: Duration) -> Result<Instant, GateError> {
    Instant::now()
        .checked_add(timeout)
        .ok_or(GateError::Invalid)
}

#[derive(Debug, Default)]
struct Gate<T> {
    state: Mutex<State<T>>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct State<T> {
    closed: bool,
    data: T,
}

impl<T> Gate<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wait<'a>(
        &self,
        state: MutexGuard<'a, State<T>>,
        until: Instant,
    ) -> MutexGuard<'a, State<T>> {
        let remaining = until.saturating_duration_since(Instant::now());
        self.changed
            .wait_timeout(state, remaining)
            .unwrap_or_else(|e| e.into_inner())
            .0
    }

    fn enter(
        &self,
        timeout: Duration,
        mut claim: impl FnMut(&mut T) -> bool,
    ) -> Result<(), GateError> {
        let until = deadline(timeout)?;
        let mut state = self.lock();
        loop {
            if state.closed {
                return Err(GateError::Closed);
            }
            if !timeout.is_zero() && Instant::now() >= until {
                return Err(GateError::Timeout);
            }
            if claim(&mut state.data) {
                return Ok(());
            }
            if timeout.is_zero() {
                return Err(GateError::Timeout);
            }
            state = self.wait(state, until);
        }
    }

    fn close(&self) {
        self.lock().closed = true;
        self.changed.notify_all();
    }
}

/// A fixed pool of permits. Admission order among waiters is unspecified.
#[derive(Debug)]
pub struct Semaphore(Gate<usize>);

impl Semaphore {
    /// Construct a pool with all permits available.
    pub fn new(capacity: usize) -> Result<Self, GateError> {
        if capacity == 0 {
            return Err(GateError::Invalid);
        }
        let pool = Self(Gate::default());
        pool.0.lock().data = capacity;
        Ok(pool)
    }

    /// Take one permit, leaving the count unchanged on failure.
    pub fn acquire(&self, timeout: Duration) -> Result<Permit<'_>, GateError> {
        self.0.enter(timeout, |free| {
            if *free == 0 {
                return false;
            }
            *free -= 1;
            true
        })?;
        Ok(Permit(self))
    }

    /// Snapshot of the number of unheld permits, including after close.
    pub fn available(&self) -> usize {
        self.0.lock().data
    }

    /// Reject new acquisitions. Existing permits remain valid until dropped.
    pub fn close(&self) {
        self.0.close();
    }
}

/// Drop to return this permit, including during unwinding.
#[derive(Debug)]
#[must_use = "keep the permit until the protected work is done"]
pub struct Permit<'a>(&'a Semaphore);

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let gate = &self.0.0;
        gate.lock().data += 1;
        // A single notified waiter might already have exhausted its deadline.
        gate.changed.notify_all();
    }
}

/// Exclusive resource IDs scoped to one registry. Different IDs can overlap.
#[derive(Debug, Default)]
pub struct Resources(Gate<BTreeSet<Arc<str>>>);

impl Resources {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Claim an exact, nonempty UTF-8 resource ID. Locks are non-reentrant.
    pub fn acquire(&self, id: &str, timeout: Duration) -> Result<ResourceGuard<'_>, GateError> {
        if id.is_empty() {
            return Err(GateError::Invalid);
        }
        let id: Arc<str> = id.into();
        self.0.enter(timeout, |busy| busy.insert(id.clone()))?;
        Ok(ResourceGuard {
            resources: self,
            id,
        })
    }

    /// Reject new claims. Held resources are released as guards are dropped.
    pub fn close(&self) {
        self.0.close();
    }
}

/// Exclusive ownership of one resource until scope exit or explicit drop.
#[derive(Debug)]
#[must_use = "keep the guard until the protected work is done"]
pub struct ResourceGuard<'a> {
    resources: &'a Resources,
    id: Arc<str>,
}

impl Drop for ResourceGuard<'_> {
    fn drop(&mut self) {
        let gate = &self.resources.0;
        gate.lock().data.remove(&self.id);
        gate.changed.notify_all();
    }
}

#[derive(Debug, Default)]
struct Round {
    generation: u64,
    arrived: usize,
    earliest: Option<Instant>,
    // Old waiters retain their own outcome even when another round completes
    // before they reacquire the lock. No unbounded generation log is needed.
    outcome: Arc<OnceLock<Result<(), GateError>>>,
}

/// A reusable rendezvous with a fixed number of arrivals per generation.
#[derive(Debug)]
pub struct Barrier {
    parties: usize,
    gate: Gate<Round>,
}

impl Barrier {
    /// Start generation zero. The party count must be positive.
    pub fn new(parties: usize) -> Result<Self, GateError> {
        if parties == 0 {
            return Err(GateError::Invalid);
        }
        Ok(Self {
            parties,
            gate: Gate::default(),
        })
    }

    /// Read the current generation to distribute to all participating workers.
    pub fn generation(&self) -> u64 {
        self.gate.lock().data.generation
    }

    fn finish(&self, state: &mut State<Round>, outcome: Result<(), GateError>) {
        let round = &mut state.data;
        round
            .outcome
            .set(outcome)
            .expect("a round finishes exactly once");
        if let Some(generation) = round.generation.checked_add(1) {
            *round = Round {
                generation,
                ..Round::default()
            };
        } else {
            state.closed = true;
        }
        self.gate.changed.notify_all();
    }

    /// Wait for all participants of this generation. The earliest timeout
    /// breaks the entire round. A late arrival cannot enter the next round.
    /// A zero budget succeeds only if this arrival completes the group.
    pub fn wait(&self, generation: u64, timeout: Duration) -> Result<(), GateError> {
        let until = deadline(timeout)?;
        let mut state = self.gate.lock();
        if state.closed {
            return Err(GateError::Closed);
        }
        let round = &mut state.data;
        if generation != round.generation {
            return Err(GateError::StaleGeneration);
        }
        // Check already waiting parties even if their timer thread has yet to
        // resume. A late last arrival must never turn a timeout into success.
        let now = Instant::now();
        if round.earliest.is_some_and(|t| t <= now) || (!timeout.is_zero() && until <= now) {
            self.finish(&mut state, Err(GateError::Timeout));
            return Err(GateError::Timeout);
        }
        round.arrived += 1;
        if round.arrived == self.parties {
            self.finish(&mut state, Ok(()));
            return Ok(());
        }
        round.earliest = Some(until.min(round.earliest.unwrap_or(until)));
        let outcome = round.outcome.clone();
        loop {
            if let Some(result) = outcome.get() {
                return *result;
            }
            let earliest = state.data.earliest.expect("waiting round has a deadline");
            if Instant::now() >= earliest {
                self.finish(&mut state, Err(GateError::Timeout));
                return Err(GateError::Timeout);
            }
            state = self.gate.wait(state, earliest);
        }
    }

    /// Abort only the named generation. Returns false for a stale request.
    pub fn cancel(&self, generation: u64) -> bool {
        let mut state = self.gate.lock();
        if state.closed || state.data.generation != generation {
            return false;
        }
        self.finish(&mut state, Err(GateError::Cancelled));
        true
    }

    /// Wake all participants with Closed and prevent new arrivals.
    pub fn close(&self) {
        let mut state = self.gate.lock();
        if !state.closed {
            state.closed = true;
            self.finish(&mut state, Err(GateError::Closed));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{panic::catch_unwind, sync::mpsc, thread};

    const POLL: Duration = Duration::ZERO;
    const LIMIT: Duration = Duration::from_secs(15);

    #[test]
    fn semaphore_capacity_timeout_and_reuse() {
        assert_eq!(Semaphore::new(0).unwrap_err(), GateError::Invalid);
        let pool = Semaphore::new(2).unwrap();
        let first = pool.acquire(POLL).unwrap();
        let second = pool.acquire(POLL).unwrap();
        assert_eq!(pool.available(), 0);
        assert_eq!(
            pool.acquire(Duration::from_millis(1)).unwrap_err(),
            GateError::Timeout
        );
        assert_eq!(pool.available(), 0);
        let (tx, rx) = mpsc::channel();
        thread::scope(|s| {
            let next = s.spawn(|| {
                assert_eq!(pool.acquire(POLL).unwrap_err(), GateError::Timeout);
                tx.send(()).unwrap();
                pool.acquire(LIMIT).unwrap()
            });
            rx.recv_timeout(LIMIT).unwrap();
            drop(first);
            let permit = next.join().unwrap();
            assert_eq!(pool.available(), 0);
            drop(permit);
        });
        drop(second);
        assert_eq!(pool.available(), 2);
    }

    #[test]
    fn close_releases_contenders_and_preserves_guards() {
        let pool = Semaphore::new(1).unwrap();
        let permit = pool.acquire(POLL).unwrap();
        let registry = Resources::new();
        let guard = registry.acquire("入力", POLL).unwrap();
        thread::scope(|s| {
            let waiter = s.spawn(|| pool.acquire(LIMIT).unwrap_err());
            let contender = s.spawn(|| registry.acquire("入力", LIMIT).unwrap_err());
            pool.close();
            registry.close();
            assert_eq!(waiter.join().unwrap(), GateError::Closed);
            assert_eq!(contender.join().unwrap(), GateError::Closed);
        });
        assert_eq!(pool.available(), 0);
        drop((permit, guard));
        assert_eq!(pool.available(), 1);
        assert_eq!(pool.acquire(POLL).unwrap_err(), GateError::Closed);
        assert_eq!(registry.acquire("別", POLL).unwrap_err(), GateError::Closed);
    }

    #[test]
    fn resource_exclusion_is_keyed_and_error_safe() {
        let registry = Resources::new();
        assert_eq!(registry.acquire("", POLL).unwrap_err(), GateError::Invalid);
        let held = registry.acquire("計測", POLL).unwrap();
        thread::scope(|s| {
            s.spawn(|| {
                assert_eq!(
                    registry.acquire("計測", POLL).unwrap_err(),
                    GateError::Timeout
                );
                let _other = registry.acquire("保存", POLL).unwrap();
            })
            .join()
            .unwrap();
        });
        drop(held);

        let fail = || -> Result<(), GateError> {
            let _guard = registry.acquire("計測", POLL)?;
            Err(GateError::Cancelled)
        };
        assert_eq!(fail(), Err(GateError::Cancelled));
        let pool = Semaphore::new(1).unwrap();
        assert!(
            catch_unwind(|| {
                let _guard = registry.acquire("計測", POLL).unwrap();
                let _permit = pool.acquire(POLL).unwrap();
                panic!("simulated worker failure");
            })
            .is_err()
        );
        assert_eq!(pool.available(), 1);
        let _again = registry.acquire("計測", POLL).unwrap();
    }

    // Observe actual arrival under the barrier lock, without guessing thread
    // scheduling order or sleeping for an assumed duration.
    fn pending(barrier: &Barrier, count: usize) {
        let until = Instant::now() + LIMIT;
        while barrier.gate.lock().data.arrived != count {
            assert!(Instant::now() < until, "missing barrier participants");
            thread::yield_now();
        }
    }

    #[test]
    fn last_arrival_releases_only_its_generation() {
        assert_eq!(Barrier::new(0).unwrap_err(), GateError::Invalid);
        let barrier = Barrier::new(3).unwrap();
        thread::scope(|s| {
            let first = s.spawn(|| barrier.wait(0, LIMIT));
            let second = s.spawn(|| barrier.wait(0, LIMIT));
            pending(&barrier, 2);
            assert!(!first.is_finished() && !second.is_finished());
            assert_eq!(barrier.wait(0, POLL), Ok(()));
            assert_eq!(barrier.generation(), 1);
            assert!(barrier.cancel(1));
            assert_eq!(first.join().unwrap(), Ok(()));
            assert_eq!(second.join().unwrap(), Ok(()));
        });
        assert_eq!(barrier.generation(), 2);
        assert_eq!(barrier.wait(1, POLL), Err(GateError::StaleGeneration));
        assert_eq!(barrier.wait(3, POLL), Err(GateError::StaleGeneration));
    }

    #[test]
    fn cancel_wakes_all_then_next_generation_succeeds() {
        let barrier = Barrier::new(3).unwrap();
        thread::scope(|s| {
            let a = s.spawn(|| barrier.wait(0, LIMIT));
            let b = s.spawn(|| barrier.wait(0, LIMIT));
            pending(&barrier, 2);
            assert!(barrier.cancel(0));
            let c = s.spawn(|| barrier.wait(1, LIMIT));
            let d = s.spawn(|| barrier.wait(1, LIMIT));
            pending(&barrier, 2);
            assert!(!barrier.cancel(0));
            assert_eq!(barrier.wait(1, POLL), Ok(()));
            for worker in [a, b] {
                assert_eq!(worker.join().unwrap(), Err(GateError::Cancelled));
            }
            for worker in [c, d] {
                assert_eq!(worker.join().unwrap(), Ok(()));
            }
        });
    }

    #[test]
    fn timeout_and_close_wake_peers() {
        let barrier = Barrier::new(3).unwrap();
        thread::scope(|s| {
            let a = s.spawn(|| barrier.wait(0, LIMIT));
            pending(&barrier, 1);
            assert_eq!(
                barrier.wait(0, Duration::from_millis(1)),
                Err(GateError::Timeout)
            );
            assert_eq!(a.join().unwrap(), Err(GateError::Timeout));
            let b = s.spawn(|| barrier.wait(1, LIMIT));
            pending(&barrier, 1);
            barrier.close();
            barrier.close();
            assert_eq!(b.join().unwrap(), Err(GateError::Closed));
            assert_eq!(barrier.wait(2, POLL), Err(GateError::Closed));
        });
    }
}
