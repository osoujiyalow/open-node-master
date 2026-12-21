//! Scenario 4. The transition graph runs a post-test loop whose first
//! iteration always stops. A zero divisor fails inside that nested frame.
use onm_core::{Op, Project, Subgraph, Value, Value::Number};
use onm_engine::state::StateSession;
use std::{sync::Barrier, thread};

fn library() -> Vec<Subgraph> {
    Project::read(r#"{
        "schema_version":1, "graph":{"nodes":[]}, "subgraphs":[
        {"id":"更新","version":1,"output":"result","graph":{"nodes":[
            {"id":"factor","op":{"param":{"index":1,"ty":"number","default":2}}},
            {"id":"previous","op":{"param":{"index":0,"ty":"number"}}},
            {"id":"result","op":{"while_loop":{"body":{"id":"step","version":1},"max_iterations":1}},
             "inputs":["previous","factor"]}
        ]}},
        {"id":"step","version":1,"output":"next","stop":"done","graph":{"nodes":[
            {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
            {"id":"index","op":{"param":{"index":1,"ty":"number"}}},
            {"id":"factor","op":{"param":{"index":2,"ty":"number"}}},
            {"id":"next","op":"divide","inputs":["state","factor"]},
            {"id":"done","op":{"constant":true}}
        ]}}]
    }"#.as_bytes()).unwrap().subgraphs
}

#[test]
fn set_read_reset_and_invalid_commands_only_affect_committed_versions() {
    let defs = library();
    let graph = defs[0].key();
    let mut session = StateSession::new(&defs, 2).unwrap();
    session.define(&graph, "左", Number(8.), 2).unwrap();
    let invoke = |op, args: &[Value]| session.invoke(&graph, "左", op, args);
    let set = invoke("set", &[Number(20.)]).unwrap();
    assert_eq!(*set.value, Number(20.));
    assert_eq!(invoke("read", &[]).unwrap(), set);
    assert_eq!(invoke("unknown", &[]).unwrap_err().code, "STATE_OPERATION");
    for (op, args) in [
        ("set", &[][..]),
        ("set", &[Value::Bool(false)]),
        ("read", &[Number(1.)]),
        ("reset", &[Number(1.)]),
        ("apply", &[Number(1.), Number(2.)]),
        ("apply", &[Value::Bool(false)]),
    ] {
        assert!(invoke(op, args).is_err());
        assert_eq!(invoke("read", &[]).unwrap(), set);
    }
    let reset = invoke("reset", &[]).unwrap();
    assert_eq!(*reset.value, Number(8.));
    assert_eq!(reset.version, 2);
    assert_eq!(invoke("read", &[]).unwrap(), reset);
    assert!(session.delayed(&graph, "左", 1).unwrap().is_none());
}

#[test]
fn concurrent_instances_keep_independent_history_through_nested_failure_and_reset() {
    let defs = library();
    let graph = defs[0].key();
    let mut session = StateSession::new(&defs, 2).unwrap();
    session.define(&graph, "左", Number(16.), 2).unwrap();
    session.define(&graph, "右", Number(30.), 2).unwrap();
    let start = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            let invoke = |op, args: &[Value]| session.invoke(&graph, "左", op, args);
            let good = invoke("apply", &[]).unwrap();
            assert_eq!(*good.value, Number(8.));
            let failure = invoke("apply", &[Number(0.)]).unwrap_err();
            assert_eq!(failure.code, "DIV_ZERO");
            assert_eq!(invoke("read", &[]).unwrap(), good);
            assert_eq!(
                *session.delayed(&graph, "左", 1).unwrap().unwrap().value,
                Number(16.)
            );
            assert_eq!(*invoke("reset", &[]).unwrap().value, Number(16.));
        });
        start.wait();
        let right = session
            .invoke(&graph, "右", "apply", &[Number(3.)])
            .unwrap();
        assert_eq!(*right.value, Number(10.));
    });
    session.retire(&graph, "左").unwrap();
    assert!(session.invoke(&graph, "左", "read", &[]).is_err());
    assert!(session.delayed(&graph, "左", 0).is_err());
    let right = session.invoke(&graph, "右", "read", &[]).unwrap();
    assert_eq!(right.version, 1);
    assert_eq!(*right.value, Number(10.));
    assert_eq!(
        *session.delayed(&graph, "右", 1).unwrap().unwrap().value,
        Number(30.)
    );
}

#[test]
fn racing_calls_return_unique_commit_order_and_preserve_all_transitions() {
    let defs = library();
    let graph = defs[0].key();
    let mut session = StateSession::new(&defs, 1).unwrap();
    session.define(&graph, "shared", Number(256.), 8).unwrap();
    let start = Barrier::new(4);
    let mut versions = thread::scope(|scope| {
        let workers = [(); 4].map(|_| {
            scope.spawn(|| {
                start.wait();
                [(); 2].map(|_| session.invoke(&graph, "shared", "apply", &[]).unwrap())
            })
        });
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });
    versions.sort_by_key(|snapshot| snapshot.version);
    for (index, snapshot) in versions.into_iter().enumerate() {
        assert_eq!(snapshot.version, index as u64 + 1);
        assert_eq!(*snapshot.value, Number(f64::from(128 >> index)));
        assert_eq!(
            session.delayed(&graph, "shared", 7 - index).unwrap(),
            Some(snapshot)
        );
    }
}

#[test]
fn invalid_graph_initial_value_and_defaults_are_rejected() {
    let mut defs = library();
    let graph = defs[0].key();
    {
        let mut session = StateSession::new(&defs, 1).unwrap();
        let mut missing = graph.clone();
        missing.version += 1;
        assert!(session.define(&missing, "A", Number(1.), 0).is_err());
        assert!(session.define(&graph, "A", Value::Bool(false), 0).is_err());
        session.define(&graph, "A", Number(1.), 0).unwrap();
    }
    let Op::Param { default, .. } = &mut defs[0].graph.nodes[0].op else {
        unreachable!()
    };
    *default = Some(Value::Bool(false));
    assert!(StateSession::new(&defs, 1).is_err());
}

#[test]
fn public_port_and_committed_state_come_from_the_same_call() {
    let mut defs = library();
    defs[0].exports.push("previous".into());
    let graph = defs[0].key();
    let mut session = StateSession::new(&defs, 1).unwrap();
    session.define(&graph, "計算", Number(20.), 1).unwrap();
    let result = session
        .invoke_with_ports(&graph, "計算", "apply", &[Number(4.)])
        .unwrap();
    assert_eq!(result.exports["previous"], Number(20.));
    assert_eq!(*result.state.value, Number(5.));
    assert_eq!(result.state.version, 1);
    assert!(
        session
            .invoke_with_ports(&graph, "計算", "read", &[])
            .unwrap()
            .exports
            .is_empty()
    );
}
