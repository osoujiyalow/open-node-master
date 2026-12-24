//! CTL-011: each successful feedback exchange returns its immediate predecessor.
#![forbid(unsafe_code)]

use onm_core::{Project, Type, Value, validate_project};
use onm_engine::state::{Scope, Snapshot, StateRun};
use std::{sync::Barrier, thread};

fn numeric(depth: usize) -> StateRun {
    let mut run = StateRun::default();
    run.define(
        Scope::Shared,
        "試料",
        Type::Number,
        Value::Number(0.0),
        depth,
    )
    .unwrap();
    run
}

fn check(sample: &Snapshot, version: u64, expected: Value) {
    assert_eq!(sample.version, version);
    assert_eq!(*sample.value, expected);
}

#[test]
fn zero_history_still_returns_the_initial_and_last_committed_samples() {
    let run = numeric(0);
    let h = run.bind(&Scope::Shared, "試料").unwrap();
    let initial = h.feedback(Value::Number(4.0)).unwrap();
    check(&initial, 0, Value::Number(0.0));
    let first = h.feedback(Value::Number(9.0)).unwrap();
    check(&first, 1, Value::Number(4.0));
    check(&h.read().unwrap(), 2, Value::Number(9.0));
    assert!(h.delayed(1).unwrap().is_none());
    // Interleaved ordinary writes remain visible to feedback.
    let set = h.set(2, Value::Number(12.0)).unwrap();
    assert_eq!(h.feedback(Value::Number(15.0)).unwrap(), set);
    let updated = h.update(|_| Ok(Value::Number(18.0))).unwrap();
    assert_eq!(h.feedback(Value::Number(21.0)).unwrap(), updated);
    assert_eq!(
        h.set(updated.version, Value::Number(0.0)).unwrap_err().code,
        "CONFLICT"
    );
    check(&first, 1, Value::Number(4.0));
}

#[test]
fn feedback_preserves_exact_japanese_text_and_reset_clears_seeds() {
    let text = |s: &str| Value::Text(s.into());
    let local = Scope::Local("計測".into());
    let mut run = StateRun::default();
    run.define_with_history(
        local.clone(),
        "モード",
        Type::Text,
        text("待機"),
        2,
        vec![text("前々回"), text("前回")],
    )
    .unwrap();
    let h = run.bind(&local, "モード").unwrap();
    let initial = h.feedback(text("が")).unwrap();
    check(&initial, 0, text("待機"));
    assert_eq!(h.delayed(1).unwrap(), Some(initial));
    check(&h.delayed(2).unwrap().unwrap(), 0, text("前回"));
    let composed = h.feedback(text("か\u{3099}")).unwrap();
    check(&composed, 1, text("が"));
    let decomposed = h.feedback(text("測定開始")).unwrap();
    check(&decomposed, 2, text("か\u{3099}"));
    assert_eq!(h.delayed(2).unwrap(), Some(composed));
    assert!(h.delayed(3).unwrap().is_none());
    let reset = h.reset().unwrap();
    check(&reset, 4, text("待機"));
    assert!(h.delayed(1).unwrap().is_none());
    assert_eq!(h.feedback(text("停止")).unwrap(), reset);
    check(&h.read().unwrap(), 5, text("停止"));
    check(&decomposed, 2, text("か\u{3099}"));
}

#[test]
fn failed_feedback_leaves_the_version_and_bounded_history_untouched() {
    let run = numeric(1);
    let h = run.bind(&Scope::Shared, "試料").unwrap();
    let initial = h.feedback(Value::Number(7.0)).unwrap();
    let committed = h.read().unwrap();
    for (invalid, code) in [
        (Value::Bool(true), "TYPE"),
        (Value::Number(f64::NAN), "NON_FINITE"),
    ] {
        let err = h.feedback(invalid).unwrap_err();
        assert_eq!(err.code, code);
        assert_eq!(err.node, "試料");
        assert_eq!(h.read().unwrap(), committed);
        assert_eq!(h.delayed(1).unwrap().as_ref(), Some(&initial));
    }
    assert_eq!(h.feedback(Value::Number(8.0)).unwrap(), committed);
    assert_eq!(h.delayed(1).unwrap(), Some(committed));
}

#[test]
fn nested_and_retired_feedback_cannot_commit() {
    let run = numeric(0);
    let h = run.bind(&Scope::Shared, "試料").unwrap();
    let err = h
        .update(|_| {
            h.feedback(Value::Number(1.0))?;
            Ok(Value::Number(2.0))
        })
        .unwrap_err();
    assert_eq!(err.code, "STATE_NESTED");
    check(&h.read().unwrap(), 0, Value::Number(0.0));
    h.retire().unwrap();
    assert_eq!(
        h.feedback(Value::Number(3.0)).unwrap_err().code,
        "STATE_MISSING"
    );
}

#[test]
fn concurrent_feedback_forms_one_unbroken_chain_of_commits() {
    const WORKERS: usize = 4;
    const SAMPLES: usize = 64;
    let run = numeric(0);
    let h = run.bind(&Scope::Shared, "試料").unwrap();
    let start = Barrier::new(WORKERS);
    let mut exchanges = thread::scope(|scope| {
        let mut workers = Vec::new();
        for worker in 0..WORKERS {
            let gate = &start;
            workers.push(scope.spawn(move || {
                gate.wait();
                (1..=SAMPLES)
                    .map(|i| {
                        let value = (worker * SAMPLES + i) as f64;
                        (h.feedback(Value::Number(value)).unwrap(), value)
                    })
                    .collect::<Vec<_>>()
            }));
        }
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(exchanges.len(), WORKERS * SAMPLES);
    // The scheduler may pick any worker. Sorting by predecessor version must
    // reconstruct every write, including the last one still in the slot.
    exchanges.sort_by_key(|(previous, _)| previous.version);
    let mut expected = 0.0;
    for (i, (previous, value)) in exchanges.iter().enumerate() {
        check(previous, i as u64, Value::Number(expected));
        expected = *value;
    }
    check(
        &h.read().unwrap(),
        exchanges.len() as u64,
        Value::Number(expected),
    );
}

#[test]
fn ordinary_graph_wires_still_reject_instantaneous_cycles() {
    let project = Project::read(
        br#"{"schema_version":2,"graph":{"nodes":[
        {"id":"left","op":"negate","inputs":["right"]},
        {"id":"right","op":"negate","inputs":["left"]},
        {"id":"out","op":"display","inputs":["right"]}
    ]},"subgraphs":[],"layout":{}}"#,
    )
    .unwrap();
    assert_eq!(validate_project(&project).unwrap_err().code, "CYCLE");
}
