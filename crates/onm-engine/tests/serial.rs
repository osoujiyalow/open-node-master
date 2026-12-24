//! SUB-007. Observe admission order, cancellation and cleanup through public calls.
#![forbid(unsafe_code)]
#![cfg(not(target_arch = "wasm32"))]

use onm_core::GraphRef;
use onm_engine::{SerialCalls, SerialError};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
        mpsc,
    },
    thread,
    time::Duration,
};

fn key(version: u32) -> GraphRef {
    GraphRef {
        id: "計測".into(),
        version,
    }
}

// Synchronization uses messages, never elapsed time. Bound the entire test
// so a regression in wakeups or cycle rejection cannot hang the test runner.
fn bounded(test: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        test();
        tx.send(()).unwrap();
    });
    if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(Duration::from_secs(10)) {
        panic!("serial call stalled");
    }
    worker.join().unwrap();
}

struct Cleanup(Arc<AtomicUsize>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        assert_eq!(self.0.swap(2, SeqCst), 1);
    }
}

#[test]
fn cancel_b_during_a_and_admit_only_c_after_failed_a_cleanup() {
    bounded(|| {
        let calls = SerialCalls::default();
        let a = calls.submit(key(1)).unwrap();
        let b = calls.submit(key(1)).unwrap();
        let c = calls.submit(key(1)).unwrap();
        assert!(a.ticket() < b.ticket() && b.ticket() < c.ticket());
        let cancel = b.cancel_handle();
        let repeated = cancel.clone();
        let state = Arc::new(AtomicUsize::new(0));
        let active = state.clone();
        let (entered, started) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let first = thread::spawn(move || {
            a.run(|| {
                assert_eq!(active.swap(1, SeqCst), 0);
                let _cleanup = Cleanup(active);
                entered.send(()).unwrap();
                resume.recv().unwrap();
                Err::<(), _>("A failed")
            })
        });
        started.recv().unwrap();
        let last = state.clone();
        let third = thread::spawn(move || {
            c.run(|| {
                assert_eq!(last.swap(3, SeqCst), 2, "C overlapped A or its cleanup");
                "C"
            })
        });
        let second = thread::spawn(move || b.run(|| panic!("cancelled B started")).unwrap_err());
        assert!(cancel.cancel());
        assert!(!repeated.cancel());
        assert_eq!(
            second.join().unwrap(),
            SerialError::Cancelled,
            "B should be released before A finishes"
        );
        assert_eq!(state.load(SeqCst), 1);
        release.send(()).unwrap();
        assert_eq!(first.join().unwrap().unwrap(), Err("A failed"));
        assert_eq!(third.join().unwrap().unwrap(), "C");
        assert_eq!(state.load(SeqCst), 3);
    });
}

#[test]
fn submission_order_survives_reverse_starts_and_dropped_waiters() {
    bounded(|| {
        let calls = SerialCalls::default();
        let head = calls.submit(key(1)).unwrap();
        let first = calls.submit(key(1)).unwrap();
        let skipped = calls.submit(key(1)).unwrap();
        let last = calls.submit(key(1)).unwrap();
        let ticket = last.ticket();
        let (send, receive) = mpsc::channel();
        let later = send.clone();
        let tail = thread::spawn(move || last.run(|| later.send("last").unwrap()));
        let front = thread::spawn(move || first.run(|| send.send("first").unwrap()));
        drop(skipped);
        drop(head);
        front.join().unwrap().unwrap();
        tail.join().unwrap().unwrap();
        assert_eq!(receive.into_iter().collect::<Vec<_>>(), ["first", "last"]);
        let next = calls.submit(key(1)).unwrap();
        assert!(next.ticket() > ticket);
        assert_eq!(next.run(|| 42).unwrap(), 42);
    });
}

#[test]
fn distinct_versions_and_ids_can_run_during_a_call() {
    bounded(|| {
        let calls = SerialCalls::default();
        let first = calls.submit(key(1)).unwrap();
        let second = calls.submit(key(2)).unwrap();
        let other = calls
            .submit(GraphRef {
                id: "記録".into(),
                version: 1,
            })
            .unwrap();
        first
            .run(|| {
                let handle = thread::spawn(move || second.run(|| 2));
                let distinct = thread::spawn(move || other.run(|| 3));
                assert_eq!(handle.join().unwrap().unwrap(), 2);
                assert_eq!(distinct.join().unwrap().unwrap(), 3);
            })
            .unwrap();
    });
}

#[test]
fn rejects_recursive_wait_without_poisoning_the_next_call() {
    bounded(|| {
        let calls = SerialCalls::default();
        calls
            .submit(key(1))
            .unwrap()
            .run(|| {
                let nested = calls.submit(key(1)).and_then(|p| p.run(|| ()));
                assert_eq!(nested, Err(SerialError::WouldDeadlock));
            })
            .unwrap();
        calls.submit(key(1)).unwrap().run(|| ()).unwrap();
    });
}

#[test]
fn unwind_runs_destructors_and_releases_the_waiting_successor() {
    bounded(|| {
        let calls = SerialCalls::default();
        let first = calls.submit(key(1)).unwrap();
        let second = calls.submit(key(1)).unwrap();
        let state = Arc::new(AtomicUsize::new(0));
        let active = state.clone();
        let successor = thread::spawn(move || second.run(|| state.load(SeqCst)));
        let failure = catch_unwind(AssertUnwindSafe(|| {
            first.run(|| {
                assert_eq!(active.swap(1, SeqCst), 0);
                let _cleanup = Cleanup(active);
                panic!("simulated call panic")
            })
        }));
        assert!(failure.is_err());
        assert_eq!(successor.join().unwrap().unwrap(), 2);
    });
}
