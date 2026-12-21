//! SYN-015. Native task cancellation is independent of data flow. A deadline
//! never terminates a thread forcibly. Retry the join to observe late cleanup.
use std::{
    collections::BTreeMap,
    io,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

type Wake = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct State {
    cancelled: bool,
    hooks: Vec<(Arc<()>, Wake)>,
}

#[derive(Default)]
struct Stop {
    state: Mutex<State>,
    changed: Condvar,
    hook_panics: AtomicUsize,
}

/// Clones share one terminal cancellation signal. Use a fresh token for a new run.
#[derive(Clone, Default)]
pub struct Cancellation(Arc<Stop>);

impl Cancellation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.state.lock().unwrap().cancelled
    }

    /// Returns true when cancelled, false if the interval elapsed first.
    pub fn wait(&self, timeout: Duration) -> bool {
        let start = Instant::now();
        let mut state = self.0.state.lock().unwrap();
        while !state.cancelled {
            let remaining = timeout.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                return false;
            }
            // Bound each OS wait even on platforms with small time fields.
            state = self
                .0
                .changed
                .wait_timeout(state, remaining.min(Duration::from_secs(3600)))
                .unwrap()
                .0;
        }
        true
    }

    fn invoke(&self, wake: Wake) {
        // One broken hook must not prevent other resources from being closed.
        if catch_unwind(AssertUnwindSafe(wake)).is_err() {
            self.0.hook_panics.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Idempotent. Run hooks without holding the state lock so they may re-enter.
    pub fn cancel(&self) {
        let hooks = {
            let mut state = self.0.state.lock().unwrap();
            if state.cancelled {
                return;
            }
            state.cancelled = true;
            std::mem::take(&mut state.hooks)
        };
        self.0.changed.notify_all();
        for (_, wake) in hooks {
            self.invoke(wake);
        }
    }
}

/// Cumulative snapshot in stable task ID order. A worker that handles a stop
/// request and returns Ok is counted as completed.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct JoinReport {
    pub completed: Vec<String>,
    pub failed: BTreeMap<String, String>,
    pub panicked: Vec<String>,
    pub unfinished: Vec<String>,
    /// Number of panicking wake hooks on this cancellation signal.
    pub callback_panics: usize,
}

enum Outcome {
    Completed,
    Failed(String),
    Panicked,
}

type Event = (String, Outcome);

/// The owner retains pending tasks across join timeouts. Dropping a live group
/// requests cancellation and detaches any remaining work. Always join explicitly
/// before releasing equipment that may still be in use.
pub struct TaskGroup {
    token: Cancellation,
    owner: Arc<()>,
    send: Sender<Event>,
    receive: Receiver<Event>,
    pending: BTreeMap<String, JoinHandle<()>>,
    finished: BTreeMap<String, Outcome>,
}

impl Default for TaskGroup {
    fn default() -> Self {
        Self::with_token(Cancellation::new())
    }
}

impl TaskGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_token(token: Cancellation) -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            token,
            owner: Arc::new(()),
            send,
            receive,
            pending: BTreeMap::new(),
            finished: BTreeMap::new(),
        }
    }

    pub fn token(&self) -> Cancellation {
        self.token.clone()
    }

    pub fn cancel(&self) {
        self.token.cancel()
    }

    /// Register a short, nonblocking wakeup, such as closing a queue. If the
    /// token has already been cancelled, the callback runs immediately.
    pub fn on_cancel(&self, callback: impl FnOnce() + Send + 'static) {
        let mut state = self.token.0.state.lock().unwrap();
        if state.cancelled {
            drop(state);
            self.token.invoke(Box::new(callback));
        } else {
            state.hooks.push((self.owner.clone(), Box::new(callback)));
        }
    }

    fn clear_hooks(&self) {
        let mut state = self.token.0.state.lock().unwrap();
        let (mine, other): (Vec<_>, Vec<_>) = std::mem::take(&mut state.hooks)
            .into_iter()
            .partition(|(owner, _)| Arc::ptr_eq(&self.owner, owner));
        state.hooks = other;
        drop(state);
        drop(mine); // Captured resources may have re-entrant destructors.
    }

    /// An error or panic in a child signals cancellation to all its peers.
    /// A child started after cancellation receives an already cancelled token.
    pub fn spawn(
        &mut self,
        id: impl Into<String>,
        work: impl FnOnce(Cancellation) -> Result<(), String> + Send + 'static,
    ) -> io::Result<()> {
        let id = id.into();
        if id.trim().is_empty() || self.pending.contains_key(&id) || self.finished.contains_key(&id)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "empty or duplicate task ID",
            ));
        }
        let task = id.clone();
        let token = self.token();
        let send = self.send.clone();
        let (started, ready) = mpsc::sync_channel(0);
        // Standard Rust has no bounded OS join. A watcher per child waits for
        // the real thread (including thread-local destructors) to exit. Only
        // then can it send completion. One slow task cannot hide other results.
        let watcher = thread::Builder::new().spawn(move || {
            let child_token = token.clone();
            let child = match thread::Builder::new().spawn(move || {
                let outcome = match catch_unwind(AssertUnwindSafe(|| work(child_token.clone()))) {
                    Ok(Ok(())) => Outcome::Completed,
                    Ok(Err(message)) => Outcome::Failed(message),
                    Err(_) => Outcome::Panicked,
                };
                // Thread-local cleanup can depend on peers observing cancellation.
                // Send the stop signal before running those destructors.
                if !matches!(outcome, Outcome::Completed) {
                    child_token.cancel();
                }
                outcome
            }) {
                Ok(handle) => handle,
                Err(error) => {
                    let _ = started.send(Err(error));
                    return;
                }
            };
            let _ = started.send(Ok(()));
            let result = child.join().unwrap_or_else(|_| {
                token.cancel();
                Outcome::Panicked
            });
            let _ = send.send((task, result));
        });
        let watcher = match watcher {
            Ok(handle) => handle,
            Err(error) => {
                self.cancel();
                return Err(error);
            }
        };
        if let Err(error) = ready
            .recv()
            .unwrap_or_else(|_| Err(io::Error::other("task startup failed")))
        {
            self.cancel();
            let _ = watcher.join();
            return Err(error);
        }
        self.pending.insert(id, watcher);
        Ok(())
    }

    pub fn cancel_and_join(&mut self, timeout: Duration) -> JoinReport {
        let start = Instant::now();
        self.cancel();
        self.join(timeout.saturating_sub(start.elapsed()))
    }

    /// Wait against one shared budget. A timeout does not cancel work. Use
    /// Duration::ZERO to poll or Duration::MAX to wait for every child.
    pub fn join(&mut self, timeout: Duration) -> JoinReport {
        let start = Instant::now();
        while !self.pending.is_empty() {
            let remaining = timeout.saturating_sub(start.elapsed());
            let wait = remaining.min(Duration::from_secs(3600));
            match self.receive.recv_timeout(wait) {
                Ok((id, outcome)) => {
                    let watcher = self.pending.remove(&id).unwrap();
                    let _ = watcher.join();
                    self.finished.insert(id, outcome);
                }
                Err(mpsc::RecvTimeoutError::Timeout) if wait < remaining => continue,
                Err(_) => break,
            }
        }
        if self.pending.is_empty() {
            self.clear_hooks();
        }
        let mut report = JoinReport {
            unfinished: self.pending.keys().cloned().collect(),
            callback_panics: self.token.0.hook_panics.load(Ordering::Relaxed),
            ..JoinReport::default()
        };
        for (id, result) in &self.finished {
            match result {
                Outcome::Completed => report.completed.push(id.clone()),
                Outcome::Failed(message) => {
                    report.failed.insert(id.clone(), message.clone());
                }
                Outcome::Panicked => report.panicked.push(id.clone()),
            }
        }
        report
    }
}

impl Drop for TaskGroup {
    fn drop(&mut self) {
        if !self.pending.is_empty() {
            self.cancel();
        }
        self.clear_hooks();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LIMIT: Duration = Duration::from_secs(5);

    #[test]
    fn failure_wakes_peers_and_join_waits_for_their_cleanup() {
        let mut group = TaskGroup::new();
        let (awake, wait) = mpsc::channel();
        let (cleaning, notified) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        group.on_cancel(move || awake.send(()).unwrap());
        group
            .spawn("recorder", move |token| {
                wait.recv_timeout(LIMIT).unwrap();
                assert!(token.is_cancelled());
                cleaning.send(()).unwrap();
                gate.recv_timeout(LIMIT).unwrap();
                Ok(())
            })
            .unwrap();
        group
            .spawn("source", |_| Err("instrument stopped".into()))
            .unwrap();
        notified.recv_timeout(LIMIT).unwrap();
        let early = group.join(Duration::from_millis(5));
        assert!(early.unfinished.iter().any(|id| id == "recorder"));
        release.send(()).unwrap();
        let done = group.join(LIMIT);
        assert!(done.unfinished.is_empty());
        assert_eq!(done.completed, ["recorder"]);
        assert_eq!(done.failed["source"], "instrument stopped");
        assert_eq!(group.join(Duration::ZERO), done);
    }

    #[test]
    fn cancellation_reports_all_unfinished_ids_and_allows_retry() {
        let mut group = TaskGroup::new();
        let mut gates = vec![];
        for id in ["z", "a"] {
            let (release, wait) = mpsc::channel();
            gates.push(release);
            group
                .spawn(id, move |token| {
                    assert!(token.wait(LIMIT));
                    wait.recv_timeout(LIMIT).unwrap();
                    Ok(())
                })
                .unwrap();
        }
        assert!(!group.token().wait(Duration::ZERO));
        assert_eq!(group.join(Duration::ZERO).unfinished, ["a", "z"]);
        assert!(!group.token().is_cancelled());
        assert_eq!(group.cancel_and_join(Duration::ZERO).unfinished, ["a", "z"]);
        for gate in gates {
            gate.send(()).unwrap();
        }
        let report = group.join(Duration::MAX);
        assert_eq!(report.completed, ["a", "z"]);
        assert!(report.unfinished.is_empty());
        assert!(report.panicked.is_empty());
    }

    #[test]
    fn panicking_worker_and_hook_do_not_mask_other_failures() {
        let mut group = TaskGroup::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let observed = calls.clone();
        let token = group.token();
        group.on_cancel(|| panic!("bad hook"));
        group.on_cancel(move || {
            token.cancel();
            observed.fetch_add(1, Ordering::SeqCst);
        });
        group.spawn("first", |_| panic!("worker failure")).unwrap();
        group
            .spawn("second", |token| {
                assert!(token.wait(LIMIT));
                Err("second error".to_string())
            })
            .unwrap();
        let report = group.join(LIMIT);
        assert_eq!(report.panicked, ["first"]);
        assert_eq!(report.failed["second"], "second error");
        assert_eq!(report.callback_panics, 1);
        group.cancel();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let late = calls.clone();
        group.on_cancel(move || {
            late.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn successful_join_releases_its_own_hooks_only() {
        let token = Cancellation::new();
        let mut first = TaskGroup::with_token(token.clone());
        let second = TaskGroup::with_token(token.clone());
        let held = Arc::new(());
        let weak = Arc::downgrade(&held);
        let (notify, recv) = mpsc::channel();
        first.on_cancel(move || drop(held));
        second.on_cancel(move || notify.send(()).unwrap());
        first.spawn("done", |_| Ok(())).unwrap();
        assert_eq!(first.join(LIMIT).completed, ["done"]);
        assert!(weak.upgrade().is_none());
        drop(first);
        assert!(!token.is_cancelled());
        token.cancel();
        recv.recv_timeout(LIMIT).unwrap();
    }

    #[test]
    fn dropped_group_wakes_outstanding_worker() {
        let (send, recv) = mpsc::channel();
        let mut group = TaskGroup::new();
        group
            .spawn("pending", move |token| {
                send.send(token.wait(LIMIT)).unwrap();
                Ok(())
            })
            .unwrap();
        assert!(group.spawn("pending", |_| Ok(())).is_err());
        assert!(group.spawn(" ", |_| Ok(())).is_err());
        drop(group);
        assert!(recv.recv_timeout(LIMIT).unwrap());
    }

    #[test]
    fn join_tracks_thread_local_cleanup() {
        struct Cleanup(mpsc::Sender<()>, mpsc::Receiver<()>);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = self.0.send(());
                let _ = self.1.recv_timeout(LIMIT);
            }
        }
        thread_local! {
            static CLEANUP: std::cell::Cell<Option<Cleanup>> = const { std::cell::Cell::new(None) };
        }
        let (started, wait) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let mut group = TaskGroup::new();
        group
            .spawn("worker", move |_| {
                CLEANUP.set(Some(Cleanup(started, gate)));
                Err("failure before cleanup".into())
            })
            .unwrap();
        wait.recv_timeout(LIMIT).unwrap();
        assert!(group.token().is_cancelled());
        assert_eq!(group.join(Duration::ZERO).unfinished, ["worker"]);
        release.send(()).unwrap();
        assert_eq!(group.join(LIMIT).failed["worker"], "failure before cleanup");
    }
}
