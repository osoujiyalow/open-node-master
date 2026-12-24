//! SUB-010. Cancellation belongs to one call, including its nested cleanup.
#![forbid(unsafe_code)]

use onm_core::{Diagnostic, GraphRef, Op, Project, Subgraph, Type, Value};
use onm_engine::invoke_subgraph_cancellable;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

fn key() -> GraphRef {
    GraphRef {
        id: "parent".into(),
        version: 2,
    }
}

fn definitions(fail_cleanup: bool) -> Vec<Subgraph> {
    let mut p = Project::read(include_bytes!("../../../examples/phase25/warmup.onm")).unwrap();
    // Lift the warmup sequence into a callable parent. The initial value
    // is already computed before cancellation but must not escape as an export.
    p.graph.nodes.truncate(2);
    p.graph.nodes[0].op = Op::Param {
        index: 0,
        ty: Type::Number,
        default: None,
    };
    let mut child = p.subgraphs.iter().find(|d| d.id == "heat").unwrap().clone();
    child.id = "child".into();
    child
        .graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "start" | "settled"));
    let Op::Sequence { steps, cleanup } = &mut p.graph.nodes[1].op else {
        unreachable!()
    };
    let heat = std::mem::replace(&mut steps[0], child.key());
    let sequence = child
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "settled")
        .unwrap();
    sequence.op = Op::Sequence {
        steps: vec![heat],
        cleanup: cleanup.clone(),
    };
    sequence.inputs = vec!["start".into()];
    if fail_cleanup {
        let reset = p.subgraphs.iter_mut().find(|d| d.id == "reset").unwrap();
        reset
            .graph
            .nodes
            .iter_mut()
            .find(|n| n.id == "standby")
            .unwrap()
            .op = Op::Divide;
    }
    p.subgraphs.push(child);
    p.subgraphs.push(Subgraph {
        id: key().id,
        version: key().version,
        graph: p.graph,
        output: "run".into(),
        exports: vec!["ambient".into()],
        stop: None,
    });
    p.subgraphs
}

const MID: &str = "settled[1]/approach@1/next";
const CHILD: &str = "call_81/parent@2/run[0]/child@1/settled[cleanup]/reset@1/";
const PARENT: &str = "call_81/parent@2/run[cleanup]/reset@1/";

#[test]
fn repeated_stop_unwinds_child_then_parent_once_and_retains_failures() {
    for jobs in [1, 4] {
        for fail in [false, true] {
            let defs = definitions(fail);
            let flag = Arc::new(AtomicBool::new(false));
            let mut trace = vec![];
            let failure = invoke_subgraph_cancellable(
                &defs,
                &key(),
                &[Value::Number(20.0)],
                81,
                jobs,
                flag.clone(),
                &mut |m| {
                    trace.push(m.id.clone());
                    if m.id.ends_with(MID) {
                        flag.store(true, Ordering::Release);
                        flag.store(true, Ordering::Release);
                    }
                },
            )
            .unwrap_err();
            assert_eq!(failure.primary.code, "CANCELLED");
            assert_eq!(trace.iter().filter(|id| id.ends_with(MID)).count(), 1);
            assert!(!trace.iter().any(|id| id.contains("settled[2]/")
                || id.contains("/readout@1/")
                || id.ends_with("/parent@2/run")));
            let attempts = trace
                .iter()
                .filter(|id| id.ends_with("/reset@1/off"))
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(attempts, [format!("{CHILD}off"), format!("{PARENT}off")]);
            if fail {
                assert_eq!(
                    failure.related,
                    [
                        Diagnostic::new("DIV_ZERO", &format!("{CHILD}standby")),
                        Diagnostic::new("DIV_ZERO", &format!("{PARENT}standby"))
                    ]
                );
            } else {
                assert!(failure.related.is_empty());
                let releases = trace
                    .iter()
                    .filter(|id| id.ends_with("/reset@1/standby"))
                    .cloned()
                    .collect::<Vec<_>>();
                assert_eq!(
                    releases,
                    [format!("{CHILD}standby"), format!("{PARENT}standby")]
                );
            }
        }
    }
}

#[test]
fn pre_cancelled_call_never_enters_the_body() {
    let error = invoke_subgraph_cancellable(
        &definitions(false),
        &key(),
        &[Value::Number(20.0)],
        80,
        2,
        Arc::new(AtomicBool::new(true)),
        &mut |m| panic!("unexpected step {}", m.id),
    )
    .unwrap_err();
    assert_eq!(error.primary.code, "CANCELLED");
    assert!(error.related.is_empty());
}

#[test]
fn independent_call_can_finish_while_first_child_is_stopped() {
    let defs = definitions(false);
    let stop = Arc::new(AtomicBool::new(false));
    let mut other = None;
    let first = invoke_subgraph_cancellable(
        &defs,
        &key(),
        &[Value::Number(18.0)],
        81,
        1,
        stop.clone(),
        &mut |m| {
            if m.id.ends_with(MID) {
                stop.store(true, Ordering::Release);
                assert!(other.is_none());
                other = Some(
                    invoke_subgraph_cancellable(
                        &defs,
                        &key(),
                        &[Value::Number(20.0)],
                        82,
                        1,
                        Arc::new(AtomicBool::new(false)),
                        &mut |_| {},
                    )
                    .unwrap(),
                );
                assert!(stop.load(Ordering::Acquire));
            }
        },
    )
    .unwrap_err();
    assert_eq!(first.primary.code, "CANCELLED");
    let result = other.unwrap();
    assert_eq!(result.call_id, 82);
    assert_eq!(result.output, Value::Array(vec![27.5, 0.5]));
    assert_eq!(result.exports["ambient"], Value::Number(20.0));
}
