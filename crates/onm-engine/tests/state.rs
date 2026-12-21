use onm_core::{Diagnostic, GraphRef, Type, Value};
use onm_engine::state::{Scope, StateRun};
use std::{panic::catch_unwind, thread};

fn counter(depth: usize) -> StateRun {
    let mut run = StateRun::default();
    run.define(
        Scope::Shared,
        "回数",
        Type::Number,
        Value::Number(0.),
        depth,
    )
    .unwrap();
    run
}

#[test]
fn namespaces_and_runs_are_independent() {
    let mut run = counter(1);
    let instance = |name: &str| Scope::Instance {
        graph: GraphRef {
            id: "測定".into(),
            version: 1,
        },
        instance: name.into(),
    };
    for scope in [instance("A"), instance("B"), Scope::Local("A".into())] {
        run.define(scope, "回数", Type::Text, Value::Text("待機".into()), 1)
            .unwrap();
    }
    assert!(run.bind(&Scope::Local("B".into()), "回数").is_err());
    let a = run.bind(&instance("A"), "回数").unwrap();
    a.set(0, Value::Text("測定中".into())).unwrap();
    a.retire().unwrap();
    assert_eq!(a.read().unwrap_err().code, "STATE_MISSING");
    assert!(run.bind(&instance("A"), "回数").is_err());
    for scope in [instance("B"), Scope::Local("A".into())] {
        assert_eq!(
            *run.bind(&scope, "回数").unwrap().read().unwrap().value,
            Value::Text("待機".into())
        );
    }
    run.bind(&Scope::Shared, "回数")
        .unwrap()
        .set(0, Value::Number(1.))
        .unwrap();
    assert_eq!(
        counter(1)
            .bind(&Scope::Shared, "回数")
            .unwrap()
            .read()
            .unwrap()
            .version,
        0
    );
}

#[test]
fn invalid_definitions_cannot_replace_existing_state() {
    let mut run = counter(0);
    for (key, x, depth, code) in [
        ("回数", 1., 0, "DUPLICATE_ID"),
        (" ", 0., 0, "EMPTY_ID"),
        ("x", f64::NAN, 0, "NON_FINITE"),
        ("x", 0., 100001, "LIMIT"),
    ] {
        assert_eq!(
            run.define(Scope::Shared, key, Type::Number, Value::Number(x), depth)
                .unwrap_err()
                .code,
            code
        );
    }
    assert!(run.bind(&Scope::Shared, "x").is_err());
    assert_eq!(
        *run.bind(&Scope::Shared, "回数")
            .unwrap()
            .read()
            .unwrap()
            .value,
        Value::Number(0.)
    );
}

#[test]
fn reset_invalidates_writers_and_clears_bounded_history() {
    let run = counter(2);
    let h = run.bind(&Scope::Shared, "回数").unwrap();
    assert!(h.delayed(1).unwrap().is_none());
    for n in 0..3 {
        h.set(n, Value::Number((n + 1) as f64)).unwrap();
    }
    for delay in 0..=2 {
        assert_eq!(h.delayed(delay).unwrap().unwrap().version, 3 - delay as u64);
    }
    assert!(h.delayed(3).unwrap().is_none());
    let reset = h.reset().unwrap();
    assert_eq!(reset.version, 4);
    assert_eq!(*reset.value, Value::Number(0.));
    assert!(h.delayed(1).unwrap().is_none());
    assert_eq!(h.set(0, Value::Number(2.)).unwrap_err().code, "CONFLICT");
}

#[test]
fn errors_and_unwind_preserve_last_commit() {
    let run = counter(1);
    let h = run.bind(&Scope::Shared, "回数").unwrap();
    let good = h.set(0, Value::Number(1.)).unwrap();
    assert_eq!(h.set(1, Value::Bool(false)).unwrap_err().code, "TYPE");
    assert_eq!(
        h.set(1, Value::Number(f64::INFINITY)).unwrap_err().code,
        "NON_FINITE"
    );
    assert_eq!(
        h.update(|_| Err(Diagnostic::new("LIMIT", "x")))
            .unwrap_err()
            .code,
        "LIMIT"
    );
    assert_eq!(
        h.update(|_| {
            h.reset()?;
            unreachable!()
        })
        .unwrap_err()
        .code,
        "STATE_NESTED"
    );
    assert!(catch_unwind(|| h.update(|_| panic!("abort callback"))).is_err());
    assert_eq!(h.read().unwrap(), good);
    assert_eq!(h.delayed(1).unwrap().unwrap().version, 0);
    h.set(1, Value::Number(2.)).unwrap();
}

#[test]
fn competing_writers_cannot_lose_updates() {
    let run = counter(0);
    let h = run.bind(&Scope::Shared, "回数").unwrap();
    thread::scope(|s| {
        let writers = [1., 2.].map(|n| s.spawn(move || h.set(0, Value::Number(n))));
        let results = writers.map(|w| w.join().unwrap());
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        assert_eq!(
            results.into_iter().find_map(Result::err).unwrap().code,
            "CONFLICT"
        );
    });
    h.reset().unwrap();
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(move || {
                for _ in 0..250 {
                    h.update(|v| {
                        let Value::Number(n) = v else { unreachable!() };
                        Ok(Value::Number(n + 1.))
                    })
                    .unwrap();
                }
            });
        }
    });
    let end = h.read().unwrap();
    assert_eq!(end.version, 1002);
    assert_eq!(*end.value, Value::Number(1000.));
    assert!(h.delayed(1).unwrap().is_none());
}

#[test]
fn reset_follows_in_progress_update_and_leaves_other_slots_alone() {
    let mut run = counter(1);
    run.define(Scope::Shared, "別", Type::Number, Value::Number(0.), 0)
        .unwrap();
    let other = run.bind(&Scope::Shared, "別").unwrap();
    let h = run.bind(&Scope::Shared, "回数").unwrap();
    let (entered, ready) = std::sync::mpsc::channel();
    let (release, wait) = std::sync::mpsc::channel();
    thread::scope(|s| {
        let worker = s.spawn(move || {
            h.update(|_| {
                entered.send(()).unwrap();
                wait.recv().unwrap();
                Ok(Value::Number(5.))
            })
            .unwrap()
        });
        ready.recv().unwrap();
        let reset = s.spawn(move || h.reset().unwrap());
        other.set(0, Value::Number(3.)).unwrap();
        release.send(()).unwrap();
        assert_eq!(worker.join().unwrap().version, 1);
        assert_eq!(reset.join().unwrap().version, 2);
    });
    assert_eq!(*h.read().unwrap().value, Value::Number(0.));
    assert_eq!(*other.read().unwrap().value, Value::Number(3.));
}

#[test]
fn seed_is_chronological_and_falls_out_before_live_samples() {
    use Value::Number;
    let mut run = StateRun::default();
    run.define_with_history(
        Scope::Shared,
        "履歴",
        Type::Number,
        Number(3.),
        2,
        vec![Number(0.), Number(1.), Number(2.)],
    )
    .unwrap();
    let h = run.bind(&Scope::Shared, "履歴").unwrap();
    let sample = |delay| h.delayed(delay).unwrap().unwrap().value.as_ref().clone();
    assert_eq!(sample(0), Number(3.));
    assert_eq!(sample(1), Number(2.));
    assert_eq!(sample(2), Number(1.));
    assert!(h.delayed(3).unwrap().is_none());
    h.set(0, Number(4.)).unwrap();
    assert_eq!(sample(1), Number(3.));
    assert_eq!(sample(2), Number(2.));
    h.reset().unwrap();
    assert_eq!(sample(0), Number(3.));
    assert!(h.delayed(1).unwrap().is_none());
}

#[test]
fn rejected_seed_does_not_install_a_partial_slot() {
    let mut run = StateRun::default();
    for (seed, code) in [
        (Value::Bool(false), "TYPE"),
        (Value::Number(f64::NAN), "NON_FINITE"),
    ] {
        let err = run
            .define_with_history(
                Scope::Shared,
                "x",
                Type::Number,
                Value::Number(0.),
                1,
                vec![seed, Value::Number(1.)],
            )
            .unwrap_err();
        assert_eq!(err.code, code);
        assert!(run.bind(&Scope::Shared, "x").is_err());
    }
}

#[test]
fn retained_budget_accounts_for_eviction_and_failed_updates() {
    // A short string with spare capacity tests retained storage without
    // writing tens of MiB of sample data.
    let text = |mib: usize| Value::Text(String::with_capacity(mib * 1024 * 1024));
    let mut run = StateRun::default();
    assert_eq!(
        run.define_with_history(Scope::Shared, "x", Type::Text, text(16), 1, vec![text(49)])
            .unwrap_err()
            .code,
        "LIMIT"
    );
    run.define_with_history(Scope::Shared, "x", Type::Text, text(16), 1, vec![text(48)])
        .unwrap();
    let h = run.bind(&Scope::Shared, "x").unwrap();
    // The seed is evicted. The shared initial allocation is counted once.
    h.set(0, text(24)).unwrap();
    h.set(1, text(24)).unwrap();
    assert_eq!(h.set(2, text(25)).unwrap_err().code, "LIMIT");
    assert_eq!(h.read().unwrap().version, 2);
    assert_eq!(h.delayed(1).unwrap().unwrap().version, 1);
    h.set(2, text(24)).unwrap();
    h.reset().unwrap();
    h.set(4, text(48)).unwrap();
}
