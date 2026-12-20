use onm_core::{Project, Value};
use onm_engine::run;

#[test]
fn schedule_and_results_are_stable_under_parallelism_and_node_reordering() {
    let mut project = Project::read(include_bytes!("../../../examples/bilingual.onm")).unwrap();
    let serial = run(&project.graph, 1).unwrap();
    assert_eq!(serial.outputs["show_length"], Value::Number(4.0));
    assert_eq!(serial.outputs["show_bytes"], Value::Number(12.0));
    assert_eq!(serial.outputs["show_value"], Value::Number(42.0));
    project.graph.nodes.reverse();
    let parallel = run(&project.graph, 4).unwrap();
    assert_eq!(serial.outputs, parallel.outputs);
    let order = |report: &onm_engine::Report| {
        report
            .trace
            .iter()
            .map(|m| (m.id.clone(), m.level))
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&serial), order(&parallel));
    let level = |id: &str| parallel.trace.iter().find(|m| m.id == id).unwrap().level;
    assert_eq!(level("sample"), level("bytes"));
    assert!(level("show_value") < level("show_length"));
    assert!(level("show_length") < level("show_bytes"));
}

#[test]
fn concurrent_failures_report_lowest_id_with_no_partial_result() {
    let p = Project::read(
        br#"{"schema_version":1,"graph":{"nodes":[
 {"id":"zero","op":{"constant":0}},
 {"id":"z","op":"divide","inputs":["zero","zero"]},
 {"id":"a","op":"divide","inputs":["zero","zero"]},
 {"id":"display","op":"display","inputs":["zero"]}
 ]}}"#,
    )
    .unwrap();
    for jobs in [1, 2, 4] {
        let error = run(&p.graph, jobs).unwrap_err();
        assert_eq!((error.code, error.node.as_str()), ("DIV_ZERO", "a"));
    }
}

#[test]
fn rejects_excessive_fanout_before_copying() {
    use onm_core::{Graph, Node, Op};
    let mut nodes = vec![Node {
        id: "source".into(),
        label: String::new(),
        op: Op::Constant(Value::Text("x".repeat(1024 * 1024))),
        inputs: vec![],
        after: vec![],
    }];
    for i in 0..65 {
        nodes.push(Node {
            id: i.to_string(),
            label: String::new(),
            op: Op::Display,
            inputs: vec!["source".into()],
            after: vec![],
        });
    }
    let graph = Graph { nodes };
    assert_eq!(run(&graph, 4).unwrap_err().code, "LIMIT");
    assert_eq!(run(&graph, 0).unwrap_err().code, "JOBS");
}
