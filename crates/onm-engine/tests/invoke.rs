//! SUB-006. Reentrant invocations share a definition, never a value frame.
#![forbid(unsafe_code)]
#![cfg(not(target_arch = "wasm32"))]

use onm_core::{GraphRef, Project, Subgraph, Value};
use onm_engine::{CallResult, invoke_subgraph};
use std::{collections::BTreeMap, sync::Barrier, thread};

fn definitions() -> Vec<Subgraph> {
    Project::read(
        r#"{
            "schema_version":2,"graph":{"nodes":[]},"layout":{},
            "subgraphs":[{"id":"測定","version":2,"output":"read","exports":["保存値","double"],
                "graph":{"nodes":[
                    {"id":"input","op":{"param":{"index":0,"ty":"number"}}},
                    {"id":"divisor","op":{"param":{"index":1,"ty":"number","default":1}}},
                    {"id":"zero","op":{"constant":0}},
                    {"id":"保存値","op":"add","inputs":["input","zero"]},
                    {"id":"double","op":"add","inputs":["保存値","保存値"]},
                    {"id":"read","op":"divide","inputs":["保存値","divisor"],"after":["double"]}
                ]}
            }]
        }"#
        .as_bytes(),
    )
    .unwrap()
    .subgraphs
}

fn verify(result: CallResult, id: u64, value: f64, divisor: f64) {
    assert_eq!(result.call_id, id);
    assert_eq!(result.output, Value::Number(value / divisor));
    assert_eq!(
        result.exports,
        BTreeMap::from([
            ("保存値".into(), Value::Number(value)),
            ("double".into(), Value::Number(value * 2.0)),
        ])
    );
}

#[test]
fn simultaneous_calls_return_independent_locals_and_named_exports() {
    let defs = definitions();
    let original = defs.clone();
    let key = defs[0].key();
    for jobs in [1, 4] {
        let start = Barrier::new(2);
        thread::scope(|scope| {
            let a = scope.spawn(|| {
                start.wait();
                invoke_subgraph(&defs, &key, &[Value::Number(2.0)], 41, jobs)
            });
            let b = scope.spawn(|| {
                start.wait();
                invoke_subgraph(&defs, &key, &[Value::Number(9.0)], 42, jobs)
            });
            // Read B first regardless of worker scheduling. Neither result
            // may reference a frame overwritten by the other invocation.
            verify(b.join().unwrap().unwrap(), 42, 9.0, 1.0);
            verify(a.join().unwrap().unwrap(), 41, 2.0, 1.0);
        });
    }
    assert_eq!(defs, original);
}

#[test]
fn division_failure_after_storing_a_local_does_not_disturb_other_calls() {
    let defs = definitions();
    let key = defs[0].key();
    let start = Barrier::new(2);
    thread::scope(|scope| {
        let bad = scope.spawn(|| {
            start.wait();
            invoke_subgraph(
                &defs,
                &key,
                &[Value::Number(77.0), Value::Number(0.0)],
                7,
                2,
            )
        });
        start.wait();
        let good =
            invoke_subgraph(&defs, &key, &[Value::Number(9.0), Value::Number(3.0)], 8, 2).unwrap();
        assert_eq!(bad.join().unwrap().unwrap_err().code, "DIV_ZERO");
        verify(good, 8, 9.0, 3.0);
    });
    // A new invocation must receive the original default, never a stale zero.
    verify(
        invoke_subgraph(&defs, &key, &[Value::Number(2.0)], 9, 1).unwrap(),
        9,
        2.0,
        1.0,
    );
}

#[test]
fn invalid_arguments_and_unknown_version_are_diagnosed_before_execution() {
    let defs = definitions();
    let key = defs[0].key();
    let number = Value::Number(1.0);
    for (args, code) in [
        (vec![], "ARITY"),
        (vec![number.clone(); 3], "ARITY"),
        (vec![Value::Bool(true)], "TYPE"),
        (vec![number.clone(), Value::Text("1".into())], "TYPE"),
    ] {
        assert_eq!(
            invoke_subgraph(&defs, &key, &args, 10, 1).unwrap_err().code,
            code
        );
    }
    let wrong = GraphRef { version: 1, ..key };
    assert_eq!(
        invoke_subgraph(&defs, &wrong, &[number], 11, 1)
            .unwrap_err()
            .code,
        "UNKNOWN_GRAPH"
    );
}

#[test]
fn queued_invocations_use_reserved_ref_and_ticket_even_after_a_failure() {
    let defs = definitions();
    let calls = onm_engine::SerialCalls::default();
    let a = calls.submit(defs[0].key()).unwrap();
    let b = calls.submit(defs[0].key()).unwrap();
    let c = calls.submit(defs[0].key()).unwrap();
    let ticket = c.ticket();
    assert!(b.cancel_handle().cancel());
    assert!(
        a.invoke(&defs, &[Value::Number(2.), Value::Number(0.)], 1)
            .unwrap()
            .is_err()
    );
    assert_eq!(
        b.invoke(&defs, &[], 1).unwrap_err(),
        onm_engine::SerialError::Cancelled
    );
    verify(
        c.invoke(&defs, &[Value::Number(9.)], 1).unwrap().unwrap(),
        ticket,
        9.,
        1.,
    );
}
