//! DBG-011. Node observations must occur inside their actual invocation.
#![forbid(unsafe_code)]

use onm_core::{
    Diagnostic, GraphRef, Op, Project,
    call_history::{CallEvent, CallLink, CallRecord, CallStatus, call_history},
};
use onm_engine::{Report, debug_project_with_calls, run_project};
use std::{cell::RefCell, collections::BTreeSet};

fn observe(project: &Project) -> (Result<Report, Diagnostic>, Vec<CallRecord>) {
    let stack = RefCell::new(Vec::<(u64, Option<GraphRef>)>::new());
    let mut events = Vec::new();
    let mut seen = BTreeSet::new();
    let result = debug_project_with_calls(
        project,
        &mut |e| {
            let active = stack.borrow();
            let (id, graph) = active
                .last()
                .expect("node observed outside an active frame");
            assert_eq!(*id, e.frame as u64);
            assert_eq!(graph.as_ref(), e.graph);
            assert_eq!(active.len(), e.depth + 1);
            seen.insert(*id);
            Ok(())
        },
        &mut |event| {
            let mut active = stack.borrow_mut();
            match &event {
                CallEvent::Start {
                    id,
                    graph,
                    parent,
                    origin,
                } => {
                    assert_eq!(*parent, active.last().map(|(id, _)| *id));
                    assert!(origin.is_none());
                    active.push((*id, graph.clone()));
                }
                CallEvent::End { id, .. } => assert_eq!(active.pop().unwrap().0, *id),
            }
            events.push(event);
        },
    );
    assert!(stack.borrow().is_empty());
    let rows = call_history(events).unwrap();
    assert!(rows.iter().all(|r| r.status.is_some()));
    if !project.graph.nodes.is_empty() {
        assert_eq!(seen, rows.iter().map(|r| r.id).collect::<BTreeSet<_>>());
    }
    (result, rows)
}

#[test]
fn empty_main_has_one_balanced_root_even_without_debug_observations() {
    let p =
        Project::read(br#"{"schema_version":2,"graph":{"nodes":[]},"subgraphs":[],"layout":{}}"#)
            .unwrap();
    let (report, rows) = observe(&p);
    assert!(report.unwrap().outputs.is_empty());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, 0);
    assert_eq!(rows[0].graph, None);
    assert_eq!(rows[0].parent, CallLink::None);
    assert_eq!(rows[0].origin, CallLink::None);
    assert_eq!(rows[0].status, Some(CallStatus::Succeeded));
}

#[test]
fn repeated_subgraph_frames_belong_to_distinct_versioned_parents() {
    let p = Project::read(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/phase25/calibration.onm"
    )))
    .unwrap();
    let (report, rows) = observe(&p);
    assert_eq!(report.unwrap().outputs, run_project(&p, 1).unwrap().outputs);
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.status == Some(CallStatus::Succeeded)));
    let mut versions = BTreeSet::new();
    for pair in [&rows[1..3], &rows[3..5]] {
        let caller = pair[0].graph.as_ref().unwrap();
        assert_eq!(caller.id, "pressure");
        assert_eq!(pair[0].parent, CallLink::Known(0));
        versions.insert(caller.version);
        let child = pair[1].graph.as_ref().unwrap();
        assert_eq!((child.id.as_str(), child.version), ("scale", 1));
        assert_eq!(pair[1].parent, CallLink::Known(pair[0].id));
    }
    assert_eq!(versions, BTreeSet::from([1, 2]));
    assert_ne!(rows[2].id, rows[4].id);
}

#[test]
fn failed_sequence_child_ends_before_successful_cleanup_and_main_stays_failed() {
    let mut p = Project::read(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/phase25/warmup.onm"
    )))
    .unwrap();
    let heat = p.subgraphs.iter_mut().find(|g| g.id == "heat").unwrap();
    let settled = heat
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "settled")
        .unwrap();
    let Op::WhileLoop { max_iterations, .. } = &mut settled.op else {
        panic!("expected loop")
    };
    *max_iterations = 1;
    let (report, rows) = observe(&p);
    assert_eq!(report.unwrap_err().code, "ITERATION_LIMIT");
    let roles: Vec<_> = rows
        .iter()
        .map(|r| r.graph.as_ref().map(|g| g.id.as_str()))
        .collect();
    assert_eq!(
        roles,
        [
            None,
            Some("heat"),
            Some("setpoint"),
            Some("approach"),
            Some("reset")
        ]
    );
    assert_eq!(rows[0].status, Some(CallStatus::Failed));
    assert_eq!(rows[1].status, Some(CallStatus::Failed));
    assert_eq!(rows[1].parent, CallLink::Known(0));
    assert_eq!(rows[2].parent, CallLink::Known(rows[1].id));
    assert_eq!(rows[3].parent, CallLink::Known(rows[1].id));
    assert_eq!(rows[4].parent, CallLink::Known(0));
    assert!(
        rows[2..]
            .iter()
            .all(|r| r.status == Some(CallStatus::Succeeded))
    );
}

#[test]
fn observer_cancellation_closes_child_and_main_once() {
    let project = Project::read(include_bytes!("../../../examples/typed_call.onm")).unwrap();
    let mut events = Vec::new();
    let result = debug_project_with_calls(
        &project,
        &mut |e| {
            if e.graph.is_some() {
                return Err(Diagnostic::new("CANCELLED", e.path));
            }
            Ok(())
        },
        &mut |e| events.push(e),
    );
    assert_eq!(result.unwrap_err().code, "CANCELLED");
    assert_eq!(events.len(), 4);
    let rows = call_history(events).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|row| row.status == Some(CallStatus::Cancelled))
    );
}
