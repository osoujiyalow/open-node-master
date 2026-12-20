#![forbid(unsafe_code)]

use onm_core::{Diagnostic, Op, Project, Value};
use onm_engine::{debug_project, run_project};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn example(name: &str) -> Project {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    Project::read(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn observing_every_example_preserves_outputs_and_trace_identity() {
    for name in [
        "bilingual.onm",
        "temperature.onm",
        "phase25/calibration.onm",
        "phase25/energy.onm",
        "phase25/inspection.onm",
        "phase25/warmup.onm",
        "phase35/waveform.onm",
    ] {
        let project = example(name);
        let expected = run_project(&project, 1).unwrap();
        let mut started = BTreeMap::new();
        let mut completed = BTreeMap::new();
        let mut frames = BTreeMap::new();
        let mut reserved = 0;
        let observed = debug_project(&project, &mut |e| {
            assert_eq!(e.graph.is_none(), e.depth == 0);
            assert_eq!(e.frame == 0, e.depth == 0);
            assert!(
                e.reserved >= reserved,
                "{name}: cumulative reservation shrank"
            );
            reserved = e.reserved;
            let context = (e.graph.cloned(), e.depth);
            if let Some(previous) = frames.insert(e.frame, context.clone()) {
                assert_eq!(previous, context, "{name}: frame changed identity");
            }
            let key = (e.frame, e.node.id.clone());
            let site = (e.path.to_owned(), e.level);
            if e.output.is_none() {
                assert!(e.elapsed.is_zero());
                assert!(
                    started.insert(key, site).is_none(),
                    "{name}: repeated start"
                );
            } else {
                assert_eq!(
                    started.remove(&key),
                    Some(site),
                    "{name}: unmatched completion"
                );
                assert!(
                    completed
                        .insert(e.path.to_owned(), (e.level, e.elapsed))
                        .is_none(),
                    "{name}: duplicate path"
                );
            }
            Ok(())
        })
        .unwrap();
        assert!(started.is_empty(), "{name}: missing completion");
        assert_eq!(frames.values().filter(|(_, depth)| *depth == 0).count(), 1);
        assert_eq!(observed.outputs, expected.outputs, "{name}");
        assert_eq!(observed.trace.len(), expected.trace.len(), "{name}");
        assert_eq!(completed.len(), expected.trace.len(), "{name}");
        for (normal, debug) in expected.trace.iter().zip(&observed.trace) {
            assert_eq!(
                (&normal.id, normal.level),
                (&debug.id, debug.level),
                "{name}"
            );
            assert_eq!(
                completed.get(&normal.id),
                Some(&(normal.level, debug.elapsed)),
                "{name}"
            );
        }
    }
}

#[test]
fn nested_calls_keep_versions_argument_order_and_separate_invocations() {
    let mut callers = BTreeMap::new();
    let mut scale_frames = BTreeSet::new();
    let mut results = Vec::new();
    debug_project(&example("phase25/calibration.onm"), &mut |e| {
        let Some(graph) = e.graph else { return Ok(()) };
        if graph.id == "pressure" && e.node.id == "pressure_bar" && e.output.is_none() {
            assert_eq!(e.depth, 1);
            assert_eq!(e.inputs.len(), 1);
            callers.insert(graph.version, (e.frame, e.inputs[0].clone()));
        }
        if graph.id == "scale" && e.node.id == "signal" {
            assert_eq!((graph.version, e.depth), (1, 2));
            if let Some(output) = e.output {
                assert!(scale_frames.insert(e.frame));
                results.push(output.clone());
            } else {
                assert_eq!(e.inputs.len(), 2);
                assert_eq!(e.inputs[1], &Value::Number(4.0));
            }
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(callers[&1].1, Value::Number(12.5));
    assert_eq!(callers[&2].1, Value::Number(12.0));
    assert_ne!(callers[&1].0, callers[&2].0);
    assert_eq!(results.len(), 2);
    assert!(results.contains(&Value::Number(8.5)));
    assert!(results.contains(&Value::Number(8.0)));
}

#[test]
fn loop_iterations_have_distinct_frames_and_preserve_intermediate_values() {
    let mut frames = BTreeSet::new();
    let mut totals = Vec::new();
    debug_project(&example("phase25/energy.onm"), &mut |e| {
        if e.graph.is_some_and(|g| g.id == "accumulate") && e.node.id == "total" {
            if let Some(value) = e.output {
                assert!(frames.insert(e.frame));
                totals.push(value.clone());
            }
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(totals, [5.0, 11.0, 18.0, 24.0].map(Value::Number));
}

#[test]
fn failed_sequence_still_observes_cleanup_once_with_original_value() {
    let mut project = example("phase25/warmup.onm");
    let heat = project
        .subgraphs
        .iter_mut()
        .find(|g| g.id == "heat")
        .unwrap();
    let settled = heat
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "settled")
        .unwrap();
    let Op::WhileLoop { max_iterations, .. } = &mut settled.op else {
        panic!("expected warmup loop")
    };
    *max_iterations = 1;
    let mut cleanup = Vec::new();
    let mut entered = false;
    let error = debug_project(&project, &mut |e| {
        match e.graph.map(|g| g.id.as_str()) {
            Some("heat") if e.node.id == "settled" => {
                assert!(e.output.is_none(), "failed loop cannot publish a result");
                entered = true;
            }
            Some("readout") => panic!("a failed step must skip the next normal step"),
            Some("reset") if e.node.id == "original" => {
                assert!(entered);
                if let Some(value) = e.output {
                    cleanup.push(value.clone());
                }
            }
            None if e.node.id == "run" => assert!(e.output.is_none()),
            _ => {}
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(error.code, "ITERATION_LIMIT");
    assert_eq!(error, run_project(&project, 1).unwrap_err());
    assert_eq!(cleanup, [Value::Number(20.0)]);
}

#[test]
fn observer_error_stops_before_or_after_a_nested_operation() {
    let project = example("phase25/energy.onm");
    for after in [false, true] {
        let mut stopped_at = None;
        let error = debug_project(&project, &mut |e| {
            assert!(stopped_at.is_none(), "event after abort: {}", e.path);
            if e.node.id == "total" && e.output.is_some() == after {
                assert_eq!(e.depth, 1);
                let abort = Diagnostic::new("OBSERVER_ABORT", e.path);
                stopped_at = Some(abort.clone());
                return Err(abort);
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error, stopped_at.expect("must reach the first loop total"));
    }
}
