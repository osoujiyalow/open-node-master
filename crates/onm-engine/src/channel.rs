//! Run-local, blocking channels for native producers and consumers.
//!
//! A FIFO preserves every accepted item unless the owner cancels the queue or
//! the producer explicitly opts into loss. A latest-value channel instead
//! gives each subscriber its own cursor into a single versioned snapshot.
//! Neither channel executes user code while holding its internal lock.
//! Use Duration::ZERO to poll or Duration::MAX to wait until ready or closed.
use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitError {
    /// A zero capacity or an exhausted notification version.
    Invalid,
    /// No progress within the specified duration.
    Timeout,
    /// The owner closed the channel.
    Closed,
}

// Centralize the wait loop so spurious wakeups never reset the timeout.
// Separate FIFO signals prevent a sender from waking another sender.
#[derive(Default)]
struct Signal {
    wake: Condvar,
    #[cfg(test)]
    waiting: std::sync::atomic::AtomicUsize,
}

impl Signal {
    fn wait<'a, S>(
        &self,
        state: MutexGuard<'a, S>,
        timeout: Duration,
        blocked: impl Fn(&S) -> bool,
    ) -> Result<MutexGuard<'a, S>, WaitError> {
        if !blocked(&state) {
            return Ok(state);
        }
        if timeout.is_zero() {
            return Err(WaitError::Timeout);
        }
        #[cfg(test)]
        self.waiting
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let outcome = if timeout == Duration::MAX {
            // Avoid constructing platform-specific deadlines outside the clock range.
            Ok(self
                .wake
                .wait_while(state, |s| blocked(s))
                .unwrap_or_else(|e| e.into_inner()))
        } else {
            let (state, elapsed) = self
                .wake
                .wait_timeout_while(state, timeout, |s| blocked(s))
                .unwrap_or_else(|e| e.into_inner());
            if elapsed.timed_out() {
                Err(WaitError::Timeout)
            } else {
                Ok(state)
            }
        };
        #[cfg(test)]
        self.waiting
            .fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        outcome
    }
}

struct Fifo<T> {
    capacity: usize,
    // None is terminal. Taking the buffer lets us drop its items outside the lock.
    items: Mutex<Option<VecDeque<T>>>,
    readable: Signal,
    writable: Signal,
}

/// Unique cancellation authority. Dropping the owner also closes the queue.
pub struct Owner<T>(Arc<Fifo<T>>);

/// Cloneable access to a queue. Dropping a handle never closes the queue.
pub struct Queue<T>(Arc<Fifo<T>>);

impl<T> Clone for Queue<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

/// Create an empty bounded queue. Storage grows on demand.
///
/// ```compile_fail
/// use onm_engine::channel::queue;
/// let (_owner, q) = queue::<u64>(1).unwrap();
/// q.send("unexpected text", std::time::Duration::ZERO).unwrap();
/// ```
pub fn queue<T>(capacity: usize) -> Result<(Owner<T>, Queue<T>), WaitError> {
    if capacity == 0 {
        return Err(WaitError::Invalid);
    }
    let fifo = Arc::new(Fifo {
        capacity,
        items: Mutex::new(Some(VecDeque::new())),
        readable: Signal::default(),
        writable: Signal::default(),
    });
    Ok((Owner(Arc::clone(&fifo)), Queue(fifo)))
}

impl<T> Owner<T> {
    /// Cancel immediately, discard buffered items and wake all waiters.
    /// For a lossless shutdown, drain the queue before calling this method.
    pub fn close(&self) {
        let old = self
            .0
            .items
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if old.is_some() {
            self.0.readable.wake.notify_all();
            self.0.writable.wake.notify_all();
        }
    }
}

impl<T> Drop for Owner<T> {
    fn drop(&mut self) {
        self.close();
    }
}

impl<T> Queue<T> {
    /// Wait for a slot. A zero timeout rejects a full queue without changing it.
    pub fn send(&self, value: T, timeout: Duration) -> Result<(), WaitError> {
        let fifo = &self.0;
        let items = fifo.items.lock().unwrap_or_else(|e| e.into_inner());
        let mut items = fifo.writable.wait(items, timeout, |state| {
            state.as_ref().is_some_and(|q| q.len() == fifo.capacity)
        })?;
        items.as_mut().ok_or(WaitError::Closed)?.push_back(value);
        fifo.readable.wake.notify_one();
        Ok(())
    }

    /// Explicitly allow discarding the oldest item, returning it if evicted.
    pub fn send_lossy(&self, value: T) -> Result<Option<T>, WaitError> {
        let fifo = &self.0;
        let mut items = fifo.items.lock().unwrap_or_else(|e| e.into_inner());
        let q = items.as_mut().ok_or(WaitError::Closed)?;
        let removed = if q.len() == fifo.capacity {
            q.pop_front()
        } else {
            None
        };
        q.push_back(value);
        fifo.readable.wake.notify_one();
        Ok(removed)
    }

    /// Dequeue the oldest accepted item. Timeout and cancellation are distinct.
    pub fn receive(&self, timeout: Duration) -> Result<T, WaitError> {
        let fifo = &self.0;
        let items = fifo.items.lock().unwrap_or_else(|e| e.into_inner());
        let mut items = fifo.readable.wait(items, timeout, |state| {
            state.as_ref().is_some_and(VecDeque::is_empty)
        })?;
        let value = items
            .as_mut()
            .ok_or(WaitError::Closed)?
            .pop_front()
            .ok_or(WaitError::Timeout)?;
        fifo.writable.wake.notify_one();
        Ok(value)
    }

    /// Snapshot of (queued items, capacity). Does not reserve any slots.
    pub fn status(&self) -> Result<(usize, usize), WaitError> {
        let items = self.0.items.lock().unwrap_or_else(|e| e.into_inner());
        Ok((
            items.as_ref().ok_or(WaitError::Closed)?.len(),
            self.0.capacity,
        ))
    }
}

struct Snapshot<T> {
    version: u64,
    value: Option<Arc<T>>,
    closed: bool,
}

struct Broadcast<T> {
    state: Mutex<Snapshot<T>>,
    changed: Signal,
}

/// Single publisher. Can be shared by reference or via an Arc.
pub struct Publisher<T>(Arc<Broadcast<T>>);

/// Independent cursor. Dropping it never blocks publication or other receivers.
pub struct Subscriber<T> {
    channel: Arc<Broadcast<T>>,
    seen: u64,
}

/// The initial version is zero and has no value. Published versions start at one.
pub fn latest<T: Clone>() -> (Publisher<T>, Subscriber<T>) {
    let publisher = Publisher(Arc::new(Broadcast {
        state: Mutex::new(Snapshot {
            version: 0,
            value: None,
            closed: false,
        }),
        changed: Signal::default(),
    }));
    let first = publisher.subscribe();
    (publisher, first)
}

impl<T> Publisher<T> {
    /// A late subscriber can immediately read the current value, if any.
    pub fn subscribe(&self) -> Subscriber<T> {
        Subscriber {
            channel: Arc::clone(&self.0),
            seen: 0,
        }
    }

    /// Replace the snapshot even if no subscribers are currently listening.
    pub fn publish(&self, value: T) -> Result<u64, WaitError> {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.closed {
            return Err(WaitError::Closed);
        }
        let version = state.version.checked_add(1).ok_or(WaitError::Invalid)?;
        let old = state.value.replace(Arc::new(value));
        state.version = version;
        drop(state);
        self.0.changed.wake.notify_all();
        drop(old);
        Ok(version)
    }

    /// Wake every subscriber. An unread final value remains available once.
    pub fn close(&self) {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        if !state.closed {
            state.closed = true;
            self.0.changed.wake.notify_all();
        }
    }
}

impl<T> Drop for Publisher<T> {
    fn drop(&mut self) {
        self.close();
    }
}

impl<T: Clone> Subscriber<T> {
    /// Return only the newest unseen version. Skipped versions are observable
    /// as a gap between consecutive version numbers.
    pub fn receive(&mut self, timeout: Duration) -> Result<(u64, T), WaitError> {
        let state = self.channel.state.lock().unwrap_or_else(|e| e.into_inner());
        let state = self
            .channel
            .changed
            .wait(state, timeout, |s| s.version == self.seen && !s.closed)?;
        if self.seen == state.version {
            return Err(WaitError::Closed);
        }
        let version = state.version;
        let value = Arc::clone(state.value.as_ref().ok_or(WaitError::Closed)?);
        drop(state);
        let snapshot = (*value).clone();
        self.seen = version;
        Ok((version, snapshot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::atomic::Ordering, thread, time::Instant};

    const POLL: Duration = Duration::ZERO;
    const LIMIT: Duration = Duration::from_secs(10);

    // Wait until all workers have entered the wait loop under the channel
    // mutex. The next closer must acquire that same mutex before it can act.
    fn enrolled(signal: &Signal, count: usize) {
        let start = Instant::now();
        while signal.waiting.load(Ordering::SeqCst) != count {
            assert!(start.elapsed() < LIMIT, "waiters failed to enroll");
            thread::yield_now();
        }
    }

    #[test]
    fn zero_capacity_and_empty_are_not_zero_samples() {
        assert!(matches!(queue::<u64>(0), Err(WaitError::Invalid)));
        let (_owner, q) = queue(2).unwrap();
        assert_eq!(q.status(), Ok((0, 2)));
        assert_eq!(q.receive(POLL), Err(WaitError::Timeout));
        q.send(0, POLL).unwrap();
        q.send(1, POLL).unwrap();
        assert_eq!(q.status(), Ok((2, 2)));
        assert_eq!(q.status(), Ok((2, 2)));
        assert_eq!(q.send(2, POLL), Err(WaitError::Timeout));
        assert_eq!(q.receive(POLL), Ok(0));
        assert_eq!(q.receive(POLL), Ok(1));
        assert_eq!(q.receive(POLL), Err(WaitError::Timeout));
    }

    #[test]
    fn timeout_does_not_enqueue_or_reset_on_spurious_wake() {
        let (_owner, q) = queue(1).unwrap();
        let timeout = Duration::from_millis(10);
        let start = Instant::now();
        assert_eq!(q.receive(timeout), Err(WaitError::Timeout));
        assert!(start.elapsed() >= timeout);
        q.send(1, POLL).unwrap();
        thread::scope(|scope| {
            let t = scope.spawn(|| q.send(2, timeout));
            // Bounded injection of notifications without changing the predicate.
            for _ in 0..100 {
                q.0.writable.wake.notify_all();
                thread::yield_now();
            }
            assert_eq!(t.join().unwrap(), Err(WaitError::Timeout));
        });
        assert_eq!(q.receive(POLL), Ok(1));
        assert_eq!(q.receive(POLL), Err(WaitError::Timeout));
    }

    #[test]
    fn loss_is_explicit_and_only_evicts_the_oldest_when_full() {
        let (_owner, q) = queue(2).unwrap();
        assert_eq!(q.send_lossy(1), Ok(None));
        assert_eq!(q.send_lossy(2), Ok(None));
        assert_eq!(q.send_lossy(3), Ok(Some(1)));
        assert_eq!(q.status(), Ok((2, 2)));
        assert_eq!(q.receive(POLL), Ok(2));
        assert_eq!(q.receive(POLL), Ok(3));
    }

    #[test]
    fn one_slot_applies_backpressure_without_reordering() {
        struct Sample(u64);
        let (_owner, q) = queue(1).unwrap();
        let sender = q.clone(); // no Sample: Clone requirement
        thread::scope(|scope| {
            scope.spawn(move || {
                for id in 0..512 {
                    sender.send(Sample(id), LIMIT).unwrap();
                    assert!(sender.status().unwrap().0 <= 1);
                }
            });
            enrolled(&q.0.writable, 1);
            for id in 0..512 {
                assert_eq!(q.receive(LIMIT).unwrap().0, id);
            }
        });
        assert_eq!(q.status(), Ok((0, 1)));
    }

    #[test]
    fn borrowed_handles_do_not_cancel_and_close_wakes_all_receivers() {
        let (owner, q) = queue::<u8>(1).unwrap();
        let borrowed = q.clone();
        thread::scope(|scope| {
            let workers: Vec<_> = (0..3).map(|_| scope.spawn(|| q.receive(LIMIT))).collect();
            enrolled(&q.0.readable, 3);
            drop(borrowed);
            assert_eq!(q.status(), Ok((0, 1)));
            owner.close();
            owner.close();
            for w in workers {
                assert_eq!(w.join().unwrap(), Err(WaitError::Closed));
            }
        });
        assert_eq!(q.status(), Err(WaitError::Closed));
        assert_eq!(q.send(3, POLL), Err(WaitError::Closed));
        assert_eq!(q.send_lossy(4), Err(WaitError::Closed));
    }

    #[test]
    fn dropping_owner_cancels_full_queue_and_all_blocked_senders() {
        let (owner, q) = queue(1).unwrap();
        q.send(0, POLL).unwrap();
        thread::scope(|scope| {
            let workers: Vec<_> = (0..3).map(|_| scope.spawn(|| q.send(1, LIMIT))).collect();
            enrolled(&q.0.writable, 3);
            drop(q.clone());
            assert_eq!(q.status(), Ok((1, 1)));
            drop(owner);
            for w in workers {
                assert_eq!(w.join().unwrap(), Err(WaitError::Closed));
            }
        });
        assert_eq!(q.receive(POLL), Err(WaitError::Closed));
    }

    #[test]
    fn subscribers_keep_independent_versions_after_disconnect() {
        let (tx, mut slow) = latest();
        assert_eq!(slow.receive(POLL), Err(WaitError::Timeout));
        assert_eq!(tx.publish("測定開始"), Ok(1));
        let mut fast = tx.subscribe();
        assert_eq!(fast.receive(POLL), Ok((1, "測定開始")));
        assert_eq!(fast.receive(POLL), Err(WaitError::Timeout));
        assert_eq!(tx.publish("計測中"), Ok(2));
        assert_eq!(fast.receive(POLL), Ok((2, "計測中")));
        drop(fast);
        assert_eq!(tx.publish("停止"), Ok(3));
        assert_eq!(slow.receive(POLL), Ok((3, "停止")));
        drop(slow);
        assert_eq!(tx.publish("終了"), Ok(4));
        let mut last = tx.subscribe();
        tx.close();
        assert_eq!(last.receive(POLL), Ok((4, "終了")));
        assert_eq!(last.receive(POLL), Err(WaitError::Closed));
        assert_eq!(tx.publish("retry"), Err(WaitError::Closed));
    }

    #[test]
    fn broadcast_and_close_wake_every_subscriber() {
        let (tx, mut a) = latest();
        let mut b = tx.subscribe();
        thread::scope(|scope| {
            let first = scope.spawn(|| a.receive(LIMIT));
            let second = scope.spawn(|| b.receive(LIMIT));
            enrolled(&tx.0.changed, 2);
            tx.publish(0).unwrap();
            assert_eq!(first.join().unwrap(), Ok((1, 0)));
            assert_eq!(second.join().unwrap(), Ok((1, 0)));
        });
        thread::scope(|scope| {
            let first = scope.spawn(|| a.receive(LIMIT));
            let second = scope.spawn(|| b.receive(LIMIT));
            enrolled(&tx.0.changed, 2);
            drop(tx);
            assert_eq!(first.join().unwrap(), Err(WaitError::Closed));
            assert_eq!(second.join().unwrap(), Err(WaitError::Closed));
        });
    }
}
