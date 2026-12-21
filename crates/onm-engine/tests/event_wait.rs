//! CTL-006. Drive the event bus entirely with simulated nanoseconds.
use onm_core::{Type, Value};
use onm_engine::events::{EventBus, WaitOutcome};
use std::sync::Arc;

fn text(value: &str) -> Value {
    Value::Text(value.into())
}

fn fixture() -> (EventBus, u64, u64) {
    let mut bus = EventBus::default();
    bus.define("状態", Type::Text).unwrap();
    bus.define("温度", Type::Number).unwrap();
    let state = bus.subscribe("状態", "表示").unwrap();
    let temperature = bus.subscribe("温度", "記録").unwrap();
    (bus, state, temperature)
}

#[test]
fn idle_deadline_calls_timeout_branch_once_across_all_handles() {
    let (mut bus, a, b) = fixture();
    let wait = bus.wait(&[a, b], Some(8)).unwrap();
    let observer = wait.clone();
    let mut timeouts = 0;
    for t in [0, 7, 8, 8, 9, u64::MAX] {
        bus.advance_to(t).unwrap();
        for handle in [&observer, &wait] {
            if let Some(outcome) = handle.take() {
                assert!(matches!(outcome, WaitOutcome::Timeout));
                assert_eq!(t, 8);
                timeouts += 1;
            }
        }
    }
    assert_eq!(timeouts, 1);
    assert!(!wait.cancel());
    assert!(bus.unsubscribe(a));
    assert!(wait.take().is_none());
}

#[test]
fn deadline_at_now_and_backwards_time_do_not_disturb_later_waits() {
    let (mut bus, a, _) = fixture();
    assert!(matches!(bus.wait(&[], Some(0)), Err(e) if e.code == "EVENT_EMPTY"));
    bus.advance_to(3).unwrap();
    for expired in [2, 3] {
        let wait = bus.wait(&[a], Some(expired)).unwrap();
        assert!(matches!(wait.take(), Some(WaitOutcome::Timeout)));
    }
    let next = bus.wait(&[a], Some(4)).unwrap();
    assert_eq!(bus.advance_to(2).unwrap_err().code, "TIME_RANGE");
    assert!(next.take().is_none());
    assert!(matches!(
        bus.wait(&[a], Some(3)).unwrap().take(),
        Some(WaitOutcome::Timeout)
    ));
    bus.advance_to(4).unwrap();
    bus.emit("状態", text("遅延"), |_, _| {}).unwrap();
    assert!(matches!(next.take(), Some(WaitOutcome::Timeout)));
    assert!(next.take().is_none());
}

#[test]
fn matching_subscription_wins_before_callback_and_retains_original_utf8_values() {
    let (mut bus, a, b) = fixture();
    let second = bus.subscribe("状態", "別画面").unwrap();
    let both = bus.wait(&[second, a, a, b], Some(5)).unwrap();
    let only_second = bus.wait(&[second], None).unwrap();
    let unrelated = bus.wait(&[b], None).unwrap();
    bus.advance_to(4).unwrap();
    let mut ids = Vec::new();
    let count = bus
        .change(
            "状態",
            text("か\u{3099}"),
            text("が"),
            |bus, delivery| {
                ids.push(delivery.id);
                if delivery.subscription == a {
                    // Recipients were snapshotted before this callback.
                    assert!(bus.unsubscribe(second));
                }
            },
        )
        .unwrap();
    assert_eq!(count, 2);
    assert_eq!(ids[0], ids[1]);
    bus.advance_to(5).unwrap();
    let mut snapshots = Vec::new();
    for (wait, expected, target) in [(both, a, "表示"), (only_second, second, "別画面")] {
        let Some(WaitOutcome::Event(event)) = wait.take() else {
            panic!("expected event")
        };
        assert_eq!(event.id, ids[0]);
        assert_eq!(event.subscription, expected);
        assert_eq!(event.source, "状態");
        assert_eq!(event.target, target);
        assert_eq!(event.old.as_deref(), Some(&text("か\u{3099}")));
        assert_eq!(*event.value, text("が"));
        snapshots.push(event);
        assert!(wait.take().is_none());
    }
    assert!(Arc::ptr_eq(&snapshots[0].value, &snapshots[1].value));
    assert!(Arc::ptr_eq(
        snapshots[0].old.as_ref().unwrap(),
        snapshots[1].old.as_ref().unwrap()
    ));
    assert!(unrelated.take().is_none());
    assert!(unrelated.exit());
    assert!(matches!(unrelated.take(), Some(WaitOutcome::Exit)));
}

#[test]
fn closure_stays_bound_to_the_old_subscription_after_reregistration() {
    let (mut bus, a, b) = fixture();
    let closed = bus.wait(&[a, b], Some(99)).unwrap();
    let retained = bus.wait(&[b], None).unwrap();
    assert!(bus.unsubscribe(a));
    assert!(!bus.unsubscribe(a));
    let replacement = bus.subscribe("状態", "表示").unwrap();
    assert_ne!(a, replacement);
    let stale = bus.wait(&[a], None).unwrap();
    let live = bus.wait(&[replacement], None).unwrap();
    bus.emit("状態", text("収録中"), |_, _| {}).unwrap();
    bus.advance_to(99).unwrap();
    for wait in [closed, stale] {
        assert!(matches!(wait.take(),Some(WaitOutcome::Closed(id)) if id == a));
        assert!(wait.take().is_none());
    }
    assert!(matches!(live.take(),Some(WaitOutcome::Event(e)) if e.subscription == replacement));
    assert!(retained.take().is_none());
    bus.emit("温度", Value::Number(20.), |_, _| {}).unwrap();
    assert!(matches!(retained.take(),Some(WaitOutcome::Event(e)) if e.subscription == b));
}

#[test]
fn rejected_and_suppressed_deliveries_leave_wait_armed() {
    let (mut bus, a, b) = fixture();
    let wait = bus.wait(&[a, b], None).unwrap();
    assert_eq!(
        bus.emit("状態", Value::Number(0.), |_, _| panic!())
            .unwrap_err()
            .code,
        "TYPE"
    );
    assert_eq!(
        bus.emit("温度", Value::Number(f64::NAN), |_, _| panic!())
            .unwrap_err()
            .code,
        "NON_FINITE"
    );
    assert_eq!(
        bus.change("状態", text("停止"), text("停止"), |_, _| panic!())
            .unwrap(),
        0
    );
    bus.suppress("状態", |bus| {
        assert_eq!(bus.emit("状態", text("無効"), |_, _| panic!()).unwrap(), 0);
    })
    .unwrap();
    assert!(wait.take().is_none());
    bus.emit("状態", text("先"), |_, _| {}).unwrap();
    bus.emit("温度", Value::Number(22.), |_, _| {}).unwrap();
    assert!(!wait.exit());
    assert!(
        matches!(wait.take(),Some(WaitOutcome::Event(e)) if e.subscription==a && *e.value==text("先") && e.old.is_none())
    );
    assert!(wait.take().is_none());
}

#[test]
fn cancelling_one_wait_does_not_cancel_peers_or_the_subscription() {
    let (mut bus, a, b) = fixture();
    let abandoned = bus.wait(&[a, b], Some(1)).unwrap();
    let observer = abandoned.clone();
    let peer = bus.wait(&[a], None).unwrap();
    assert!(observer.cancel());
    assert!(!abandoned.cancel());
    assert!(!abandoned.exit());
    bus.advance_to(1).unwrap();
    bus.emit("状態", text("運転"), |_, _| {}).unwrap();
    assert!(matches!(abandoned.take(), Some(WaitOutcome::Cancelled)));
    assert!(observer.take().is_none());
    assert!(matches!(peer.take(), Some(WaitOutcome::Event(_))));
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn a_cross_thread_cancel_and_timeout_share_one_completion() {
    use std::{sync::Barrier, thread};
    let (mut bus, a, _) = fixture();
    let wait = bus.wait(&[a], Some(9)).unwrap();
    let gate = Barrier::new(2);
    let cancelled = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            gate.wait();
            wait.cancel()
        });
        gate.wait();
        bus.advance_to(9).unwrap();
        worker.join().unwrap()
    });
    let expected = if cancelled {
        WaitOutcome::Cancelled
    } else {
        WaitOutcome::Timeout
    };
    assert_eq!(wait.take(), Some(expected));
    assert!(wait.take().is_none());
    assert!(!wait.exit());
}

#[test]
fn ending_a_run_releases_pending_waits_without_replacing_delivered_results() {
    let (mut bus, a, b) = fixture();
    let pending = bus.wait(&[a], None).unwrap();
    let delivered = bus.wait(&[b], Some(110)).unwrap();
    bus.emit("温度", Value::Number(27.5), |_, _| {}).unwrap();
    drop(bus);
    assert_eq!(pending.take(), Some(WaitOutcome::Exit));
    assert!(pending.take().is_none());
    assert!(
        matches!(delivered.take(),Some(WaitOutcome::Event(e)) if *e.value==Value::Number(27.5))
    );
}
