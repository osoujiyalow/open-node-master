use onm_core::{Op, Project, Value, WaitMode, validate_project};
use onm_engine::run_project;

const DEMO: &str = include_str!("../../../examples/timing/timing.onm");
fn demo() -> Project {
    Project::read(DEMO.as_bytes()).unwrap()
}

#[test]
fn grid_and_relative_share_work_but_have_distinct_start_times() {
    let mut project = demo();
    let boundary = run_project(&project, 1).unwrap().outputs;
    for (name, expected) in [
        ("starts", vec![3000., 10000., 20000., 40000., 50000.]),
        ("intervals", vec![7000., 10000., 20000., 10000.]),
        ("jitter", vec![-3000., 0., 10000., 0.]),
        ("max_jitter", vec![10000.]),
        ("overrun", vec![0., 0., 5000., 0., 0.]),
        ("skipped", vec![0., 0., 1., 0., 0.]),
    ] {
        assert_eq!(boundary[name], Value::Array(expected));
    }
    project.graph.nodes.reverse();
    let bytes = project.to_v2_bytes().unwrap();
    let mut p = Project::read(&bytes).unwrap();
    assert_eq!(run_project(&p, 4).unwrap().outputs, boundary);
    let node = p.graph.nodes.iter_mut().find(|n| n.id == "pace").unwrap();
    let Op::Periodic(config) = &mut node.op else {
        unreachable!()
    };
    config.mode = WaitMode::Relative;
    let relative = run_project(&p, 2).unwrap().outputs;
    assert_eq!(
        relative["starts"],
        Value::Array(vec![3000., 15000., 28000., 53000., 73000.])
    );
    assert_eq!(relative["max_jitter"], Value::Array(vec![15000.]));
}
#[test]
fn no_cross_talk_between_two_loops() {
    let mut p = demo();
    let mut other = p.graph.nodes[1].clone();
    other.id = "relative".into();
    let Op::Periodic(cfg) = &mut other.op else {
        unreachable!()
    };
    cfg.mode = WaitMode::Relative;
    p.graph.nodes.push(other);
    let tap = p
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "tap_jitter")
        .unwrap();
    tap.inputs[0] = "relative".to_owned();
    let outputs = run_project(&p, 4).unwrap().outputs;
    assert_eq!(
        outputs["jitter"],
        Value::Array(vec![2000., 3000., 15000., 10000.])
    );
    assert_eq!(outputs["max_jitter"], Value::Array(vec![10000.]));
}
#[test]
fn invalid_input_never_becomes_a_measurement() {
    let mut p = demo();
    for x in [-1., 0.5, 60_000_001.] {
        p.graph.nodes[0].op = Op::Constant(Value::Array(vec![x]));
        let err = run_project(&p, 2).unwrap_err();
        assert_eq!((err.code, err.node.as_str()), ("TIME_RANGE", "pace"));
    }
    p.graph.nodes[0].op = Op::Constant(Value::Array(vec![0.]));
    let outputs = run_project(&p, 1).unwrap().outputs;
    assert_eq!(outputs["max_jitter"], Value::Array(vec![]));
    p.graph.nodes[3].inputs[0] = "work".to_owned();
    assert_eq!(validate_project(&p).unwrap_err().code, "TIME_SOURCE");
}
#[test]
fn reject_incompatible_version_and_bad_period() {
    let old = DEMO.replace("\"schema_version\": 2", "\"schema_version\": 1");
    assert_eq!(Project::read(old.as_bytes()).unwrap_err().code, "VERSION");
    let mut p = demo();
    let Op::Periodic(config) = &mut p.graph.nodes[1].op else {
        unreachable!()
    };
    config.period_us = 0;
    assert_eq!(validate_project(&p).unwrap_err().code, "TIME_CONFIG");
}
