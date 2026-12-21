//! Scenario 5 after reading the scalar sample, plus required call bindings.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Value, validate_project};
use onm_engine::{debug_project, run_project};

fn example() -> Project {
    Project::read(include_bytes!("../../../examples/comparison.onm")).unwrap()
}

fn node<'a>(project: &'a mut Project, id: &str) -> &'a mut Node {
    project.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn scalar(dtype: Kind, value: &str) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: value.into(),
    })
}

#[test]
fn one_promoted_sum_supplies_both_thresholds_after_save() {
    let p = Project::read(&example().to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(r.outputs["corrected"], scalar(Kind::I16, "254"));
        assert_eq!(r.outputs["at_low"], Value::Bool(true));
        assert_eq!(r.outputs["at_high"], Value::Bool(false));
        assert_eq!(
            r.trace
                .iter()
                .filter(|m| m.id == "adjust/correction@1/sum")
                .count(),
            1
        );
    }
}

fn assert_blocked(p: &Project, expected: Diagnostic) {
    assert_eq!(validate_project(p).unwrap_err(), expected);
    let mut visits = 0;
    let failure = debug_project(p, &mut |_| {
        visits += 1;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(failure, expected);
    assert_eq!(visits, 0);
    assert_eq!(run_project(p, 4).unwrap_err(), expected);
}

#[test]
fn missing_bindings_block_every_node_and_list_port_ids_in_index_order() {
    let mut p = example();
    p.subgraphs[0].graph.nodes.reverse();
    for (inputs, missing) in [
        (vec!["source"], r#"["補正"]"#),
        (vec!["source", ""], r#"["補正"]"#),
        (vec!["", "offset"], r#"["value"]"#),
        (vec![], r#"["value","補正"]"#),
        (vec!["", ""], r#"["value","補正"]"#),
    ] {
        node(&mut p, "adjust").inputs = inputs.into_iter().map(String::from).collect();
        assert_blocked(
            &p,
            Diagnostic::new("ARITY", &format!("adjust missing={missing}")),
        );
    }
}

#[test]
fn dangling_wrong_type_and_excess_inputs_are_not_missing_ports() {
    let mut p = example();
    for (inputs, code) in [
        (vec!["source", "deleted"], "UNKNOWN_NODE"),
        (vec!["source", "source"], "TYPE"),
        (vec!["source", "offset", "offset"], "ARITY"),
    ] {
        node(&mut p, "adjust").inputs = inputs.into_iter().map(String::from).collect();
        assert_blocked(&p, Diagnostic::new(code, "adjust"));
    }
}

#[test]
fn zero_and_false_are_connected_and_a_default_is_not_required() {
    let mut p = Project::read(
        r#"{
        "schema_version":2,
        "graph":{"nodes":[
            {"id":"zero","op":{"constant":0}},
            {"id":"off","op":{"constant":false}},
            {"id":"invoke","op":{"call":{"id":"gate","version":1}},"inputs":["zero","off"]},
            {"id":"out","op":"display","inputs":["invoke"]}
        ]},
        "subgraphs":[{"id":"gate","version":1,"output":"enable","graph":{"nodes":[
            {"id":"enable","label":"有効 / Enabled","op":{"param":{"index":1,"ty":"bool"}}},
            {"id":"optional","op":{"param":{"index":2,"ty":"number","default":7}}},
            {"id":"reading","op":{"param":{"index":0,"ty":"number"}}}
        ]}}],
        "layout":{}
    }"#
        .as_bytes(),
    )
    .unwrap();
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["out"],
        Value::Bool(false)
    );
    node(&mut p, "invoke").inputs.pop();
    assert_blocked(&p, Diagnostic::new("ARITY", r#"invoke missing=["enable"]"#));
    node(&mut p, "invoke").inputs.clear();
    assert_blocked(
        &p,
        Diagnostic::new("ARITY", r#"invoke missing=["reading","enable"]"#),
    );
}

fn comparison(a: Value, b: Value) -> Project {
    let mut p = Project::read(
        br#"{
        "schema_version":2,
        "graph":{"nodes":[
            {"id":"a","op":{"constant":0}},
            {"id":"b","op":{"constant":0}},
            {"id":"test","op":"greater_equal","inputs":["a","b"]},
            {"id":"out","op":"display","inputs":["test"]}
        ]},
        "subgraphs":[],"layout":{}
    }"#,
    )
    .unwrap();
    node(&mut p, "a").op = Op::Constant(a);
    node(&mut p, "b").op = Op::Constant(b);
    p
}

#[test]
fn greater_equal_is_inclusive_and_does_not_round_wide_integers() {
    for (a, b, expected) in [
        (Value::Number(-0.), Value::Number(0.), true),
        (Value::Number(2.), Value::Number(3.), false),
        (scalar(Kind::U8, "0"), scalar(Kind::I8, "-1"), true),
        (
            scalar(Kind::U64, "9007199254740992"),
            scalar(Kind::U64, "9007199254740993"),
            false,
        ),
    ] {
        assert_eq!(
            run_project(&comparison(a, b), 1).unwrap().outputs["out"],
            Value::Bool(expected)
        );
    }
}

#[test]
fn comparison_gate_preserves_v1_strict_greater_and_numeric_checks() {
    let mut p = comparison(Value::Number(2.), Value::Number(2.));
    assert_eq!(node(&mut p, "test").op, Op::GreaterEqual);
    p.schema_version = 1;
    assert_blocked(&p, Diagnostic::new("VERSION", "test"));
    node(&mut p, "test").op = Op::Greater;
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["out"],
        Value::Bool(false)
    );
    let mut p = comparison(Value::Bool(true), Value::Number(1.));
    assert_blocked(&p, Diagnostic::new("TYPE", "test"));
    node(&mut p, "test").inputs.pop();
    assert_blocked(&p, Diagnostic::new("ARITY", "test"));
    let p = comparison(scalar(Kind::I64, "0"), scalar(Kind::U64, "0"));
    assert_blocked(&p, Diagnostic::new("PROMOTION", "test"));
}
