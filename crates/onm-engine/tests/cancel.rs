//! CTL-002: request cancellation at deterministic completion boundaries, without timers.
use onm_core::{Diagnostic, Op, Project, Value};
use onm_engine::{Report, RunFailure, run_project_cancellable, run_project_detailed};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

fn warmup() -> Project {
    Project::read(include_bytes!("../../../examples/phase25/warmup.onm")).unwrap()
}

// Wrap heat (which contains a While) in another Sequence. Both invocations use
// reset, but they have separate cleanup obligations and distinct trace paths.
fn nested() -> Project {
    let mut p = warmup();
    let mut inner = p.subgraphs.iter().find(|d| d.id == "heat").unwrap().clone();
    inner.id = "inner".into();
    inner
        .graph
        .nodes
        .retain(|n| n.id == "start" || n.id == "settled");
    let Op::Sequence { steps, cleanup } = &mut p.graph.nodes[1].op else {
        unreachable!()
    };
    let heat = std::mem::replace(&mut steps[0], inner.key());
    let call = inner
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "settled")
        .unwrap();
    call.op = Op::Sequence {
        steps: vec![heat],
        cleanup: cleanup.clone(),
    };
    call.inputs = vec!["start".into()];
    p.subgraphs.push(inner);
    p
}

fn observe(p: &Project, jobs: usize, trigger: &str) -> (Result<Report, RunFailure>, Vec<String>) {
    let flag = Arc::new(AtomicBool::new(false));
    let mut ids = Vec::new();
    let result = run_project_cancellable(p, jobs, Arc::clone(&flag), &mut |m| {
        ids.push(m.id.clone());
        if m.id.ends_with(trigger) || flag.load(Ordering::Acquire) {
            // Repeated requests during unwinding must never restart or cut short cleanup.
            flag.store(true, Ordering::Release);
            flag.store(true, Ordering::Release);
        }
    });
    (result, ids)
}

const MID_LOOP: &str = "settled[1]/approach@1/next";
const OUTER: &str = "run[cleanup]/reset@1/standby";
const INNER: &str = "run[0]/inner@1/settled[cleanup]/reset@1/standby";

fn stopped(ids: &[String]) {
    assert_eq!(ids.iter().filter(|id| id.ends_with(MID_LOOP)).count(), 1);
    assert!(!ids.iter().any(|id| id.contains("settled[2]/")));
    assert!(!ids.iter().any(|id| id.contains("/readout@1/")));
    assert!(!ids.iter().any(|id| id == "reading_c"));
}

fn cleanups(ids: &[String]) -> Vec<&str> {
    ids.iter()
        .map(String::as_str)
        .filter(|id| id.ends_with("/reset@1/standby"))
        .collect()
}

#[test]
fn pre_cancelled_does_not_enter_the_sequence() {
    for jobs in [1, 4] {
        let flag = Arc::new(AtomicBool::new(true));
        let error = run_project_cancellable(&warmup(), jobs, flag, &mut |m| {
            panic!("unexpected completion: {}", m.id)
        })
        .unwrap_err();
        assert_eq!(error.primary.code, "CANCELLED");
        assert!(error.related.is_empty());
    }
}

#[test]
fn successful_run_reports_each_completion_once_in_trace_order() {
    for p in [warmup(), nested()] {
        for jobs in [1, 4] {
            let usual = run_project_detailed(&p, jobs).unwrap();
            let (result, ids) = observe(&p, jobs, "never");
            let report = result.unwrap();
            assert_eq!(report.outputs["reading_c"], Value::Array(vec![27.5, 0.5]));
            assert_eq!(report.outputs, usual.outputs);
            for trace in [usual.trace, report.trace] {
                assert_eq!(ids, trace.into_iter().map(|m| m.id).collect::<Vec<_>>());
            }
        }
    }
}

#[test]
fn cancelling_inside_while_skips_later_work_and_unwinds_once() {
    for jobs in [1, 4] {
        for (p, expected) in [(warmup(), vec![OUTER]), (nested(), vec![INNER, OUTER])] {
            let (result, ids) = observe(&p, jobs, MID_LOOP);
            let error = result.unwrap_err();
            assert_eq!(error.primary.code, "CANCELLED");
            assert!(error.related.is_empty());
            stopped(&ids);
            assert_eq!(cleanups(&ids), expected);
        }
    }
}

#[test]
fn cancellation_during_inner_cleanup_finishes_both_cleanups_before_returning() {
    for jobs in [1, 4] {
        let (result, ids) = observe(&nested(), jobs, "/reset@1/off");
        let error = result.unwrap_err();
        assert_eq!(error.primary.code, "CANCELLED");
        assert!(error.related.is_empty());
        assert_eq!(cleanups(&ids), [INNER, OUTER]);
        assert!(
            !ids.iter()
                .any(|id| id.contains("/readout@1/") || id == "reading_c")
        );
    }
}

#[test]
fn cleanup_errors_are_secondary_to_cancellation_in_unwind_order() {
    let mut p = nested();
    let reset = p.subgraphs.iter_mut().find(|d| d.id == "reset").unwrap();
    let standby = reset
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "standby")
        .unwrap();
    standby.op = Op::Divide;
    for jobs in [1, 4] {
        let (result, _) = observe(&p, jobs, "/reset@1/off");
        let error = result.unwrap_err();
        assert_eq!(error.primary.code, "CANCELLED");
        assert_eq!(
            error.related,
            [
                Diagnostic::new("DIV_ZERO", INNER),
                Diagnostic::new("DIV_ZERO", OUTER)
            ]
        );
        let (result, ids) = observe(&p, jobs, MID_LOOP);
        let error = result.unwrap_err();
        stopped(&ids);
        assert_eq!(error.primary.code, "CANCELLED");
        assert_eq!(
            error.related,
            [
                Diagnostic::new("DIV_ZERO", INNER),
                Diagnostic::new("DIV_ZERO", OUTER)
            ]
        );
        assert_eq!(
            ids.iter().filter(|id| id.ends_with("/reset@1/off")).count(),
            2
        );
    }
}

#[test]
fn parallel_batch_finishes_before_cancellation() {
    let mut p = warmup();
    let mut other = p.graph.nodes[0].clone();
    other.id = "extra".into();
    p.graph.nodes.push(other);
    let (result, ids) = observe(&p, 4, "ambient");
    assert_eq!(result.unwrap_err().primary.code, "CANCELLED");
    assert_eq!(ids, ["ambient", "extra"]);
}
