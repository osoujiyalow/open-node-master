use onm_core::{Project, Value, validate_project};
use onm_engine::run_project;

const INSPECTION: &str = include_str!("../../../examples/phase25/inspection.onm");
#[test]
fn two_typed_outputs_from_one_evaluation() {
    let p = Project::read(INSPECTION.as_bytes()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(r.outputs["difference_c"], Value::Number(2.5));
        assert_eq!(r.outputs["over_limit"], Value::Bool(true));
        assert_eq!(
            r.trace
                .iter()
                .filter(|m| m.id == "inspect/温度判定@1/超過")
                .count(),
            1
        );
    }
}

#[test]
fn only_declared_additional_outputs_are_visible() {
    for malformed in [
        INSPECTION.replace(r#""exports":["超過"]"#, r#""exports":["超過","超過"]"#),
        INSPECTION.replace(r#""exports":["超過"]"#, r#""exports":["missing"]"#),
        INSPECTION.replace(r#""exports":["超過"]"#, r#""exports":["差"]"#),
        INSPECTION.replace(r#""port":{"id":"超過"}"#, r#""port":{"id":"温度"}"#),
        INSPECTION.replace(r#""inputs":["inspect"]"#, r#""inputs":["reading"]"#),
    ] {
        let p = Project::read(malformed.as_bytes()).unwrap();
        assert_eq!(validate_project(&p).unwrap_err().code, "OUTPUT");
    }
}

#[test]
fn bundled_examples_match_independent_calculations() {
    for (json, id, expected) in [
        (
            include_bytes!("../../../examples/phase25/energy.onm").as_slice(),
            "history_j",
            Value::Array(vec![5., 11., 18., 24.]),
        ),
        (
            include_bytes!("../../../examples/phase25/calibration.onm").as_slice(),
            "adjustment_bar",
            Value::Number(-3.125),
        ),
        (
            include_bytes!("../../../examples/phase25/warmup.onm").as_slice(),
            "reading_c",
            Value::Array(vec![27.5, 0.5]),
        ),
    ] {
        let project = Project::read(json).unwrap();
        let one = run_project(&project, 1).unwrap();
        assert_eq!(one.outputs[id], expected);
        assert_eq!(one.outputs, run_project(&project, 4).unwrap().outputs);
    }
}

#[test]
fn defaults_only_fill_absent_trailing_ports() {
    use onm_core::{Op, Value};
    let mut p = Project::read(INSPECTION.as_bytes()).unwrap();
    let result = |p: &Project| run_project(p, 1).unwrap().outputs["difference_c"].clone();
    let find = |name: &str| p.graph.nodes.iter().position(|n| n.id == name).unwrap();
    let inspect = find("inspect");
    let threshold = find("threshold");
    p.graph.nodes[threshold].op = Op::Constant(Value::Number(0.));
    assert_eq!(result(&p), Value::Number(27.5));
    p.graph.nodes[inspect].inputs.pop();
    assert_eq!(result(&p), Value::Number(2.5));
    p.graph.nodes[inspect].inputs.clear();
    assert_eq!(validate_project(&p).unwrap_err().code, "ARITY");
    let malformed = INSPECTION.replace("\"default\":25", "\"default\":false");
    assert_eq!(
        validate_project(&Project::read(malformed.as_bytes()).unwrap())
            .unwrap_err()
            .code,
        "TYPE"
    );
}
