use onm_core::{Op, Project, Value, validate_project};
use onm_engine::run_project;

fn demo() -> Project {
    Project::read(include_bytes!("../../../examples/pipeline.onm")).unwrap()
}
#[test]
fn snapshots_are_per_run_and_independent_of_scheduling() {
    let mut project = demo();
    let report = run_project(&project, 1).unwrap();
    for (name, data) in [
        ("recorded", vec![0., 1., 2., 3., 4., 5.]),
        ("preview", vec![2., 5.]),
        ("versions", vec![3., 6.]),
        ("depth", vec![0., 1., 1., 2., 2., 2.]),
        ("waits", vec![0., 0., 0., 0., 0., 1.]),
    ] {
        assert_eq!(report.outputs[name], Value::Array(data))
    }
    project.graph.nodes.reverse();
    assert_eq!(report.outputs, run_project(&project, 4).unwrap().outputs);
    let pipe = project
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "pipe")
        .unwrap();
    let Op::Pipeline(config) = &mut pipe.op else {
        unreachable!()
    };
    config.display_every = 0;
    let muted = run_project(&project, 2).unwrap();
    assert_eq!(muted.outputs["recorded"], report.outputs["recorded"]);
    assert_eq!(muted.outputs["preview"], Value::Array(vec![]));
}
#[test]
fn timeout_does_not_publish_or_poison_retries() {
    let mut project = demo();
    let Op::Pipeline(config) = &mut project.graph.nodes[1].op else {
        unreachable!()
    };
    config.timeout_ms = 0;
    let error = run_project(&project, 4).unwrap_err();
    assert_eq!((error.code, error.node.as_str()), ("TIMEOUT", "pipe"));
    let Op::Pipeline(config) = &mut project.graph.nodes[1].op else {
        unreachable!()
    };
    config.timeout_ms = 1;
    assert!(run_project(&project, 4).is_ok());
}
#[test]
fn reject_invalid_source_config_and_old_format() {
    let mut p = demo();
    p.graph.nodes[3].inputs[0] = "source".into();
    assert_eq!(validate_project(&p).unwrap_err().code, "SYNC_SOURCE");
    let mut p = demo();
    let Op::Pipeline(config) = &mut p.graph.nodes[1].op else {
        unreachable!()
    };
    config.capacity = 0;
    assert_eq!(validate_project(&p).unwrap_err().code, "SYNC_CONFIG");
    let old = include_str!("../../../examples/pipeline.onm")
        .replace("\"schema_version\": 2", "\"schema_version\": 1");
    assert_eq!(Project::read(old.as_bytes()).unwrap_err().code, "VERSION");
}
