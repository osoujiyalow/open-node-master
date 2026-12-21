//! LOG-010..013. Boolean logic and fixed-width integer operations are distinct.
use onm_core::Value::{Bool, Number};
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Value,
    diagnostics::{Warning, with_warnings},
    validate_project,
};
use onm_engine::{debug_project, run_project};

fn example() -> Project {
    Project::read(include_bytes!("../../../examples/logic.onm")).unwrap()
}

fn scalar(dtype: Kind, n: i128) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: n.to_string(),
    })
}

fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
    Node {
        id: id.into(),
        op,
        label: String::new(),
        inputs: inputs.iter().map(|s| s.to_string()).collect(),
        after: vec![],
    }
}

fn project(op: Op, a: Value, b: Option<Value>) -> Project {
    let mut nodes = vec![node("a", Op::Constant(a), &[])];
    if let Some(b) = b {
        nodes.push(node("b", Op::Constant(b), &[]));
        nodes.push(node("logic", op, &["a", "b"]));
    } else {
        nodes.push(node("logic", op, &["a"]));
    }
    nodes.push(node("out", Op::Display, &["logic"]));
    Project {
        schema_version: 2,
        graph: Graph { nodes },
        subgraphs: vec![],
        layout: Default::default(),
    }
}

fn eval(op: Op, a: Value, b: Option<Value>) -> Result<Value, Diagnostic> {
    Ok(run_project(&project(op, a, b), 1)?
        .outputs
        .remove("out")
        .unwrap())
}

#[test]
fn example_keeps_all_seven_results_after_save() {
    let p = example();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["bool_and_out"], Bool(false));
    assert_eq!(out["bool_or_out"], Bool(true));
    assert_eq!(out["bool_xor_out"], Bool(true));
    assert_eq!(out["bool_not_out"], Bool(false));
    assert_eq!(out["bit_and_out"], scalar(Kind::U8, 0x0c));
    assert_eq!(out["bit_xor_out"], scalar(Kind::U8, 0xa5));
    assert_eq!(out["bit_not_out"], scalar(Kind::U8, 254));
    assert_eq!(out, run_project(&reopened, 4).unwrap().outputs);
}

#[test]
fn complete_boolean_truth_tables() {
    for a in [false, true] {
        assert_eq!(eval(Op::BoolNot, Bool(a), None).unwrap(), Bool(!a));
        for b in [false, true] {
            for (op, expected) in [
                (Op::BoolAnd, a && b),
                (Op::BoolOr, a || b),
                (Op::BoolXor, a != b),
            ] {
                assert_eq!(eval(op, Bool(a), Some(Bool(b))).unwrap(), Bool(expected));
            }
        }
    }
}

#[test]
fn all_integer_widths_include_the_sign_bit_without_promotion() {
    use Kind::*;
    for (signed, unsigned, width) in [(I8, U8, 8), (I16, U16, 16), (I32, U32, 32), (I64, U64, 64)] {
        let top = 1_i128 << (width - 1);
        let all = 2 * top - 1;
        let u = |n| scalar(unsigned, n);
        let i = |n| scalar(signed, n);
        assert_eq!(eval(Op::BitNot, u(1), None).unwrap(), u(all - 1));
        assert_eq!(eval(Op::BitAnd, u(all), Some(u(top))).unwrap(), u(top));
        assert_eq!(eval(Op::BitXor, u(all), Some(u(top))).unwrap(), u(top - 1));
        assert_eq!(eval(Op::BitNot, i(-top), None).unwrap(), i(top - 1));
        assert_eq!(eval(Op::BitNot, i(0), None).unwrap(), i(-1));
        assert_eq!(eval(Op::BitAnd, i(-1), Some(i(-top))).unwrap(), i(-top));
        assert_eq!(eval(Op::BitXor, i(top - 1), Some(i(-top))).unwrap(), i(-1));
    }
}

#[test]
fn bool_and_or_do_not_skip_a_late_or_failed_second_input() {
    for (op, first) in [(Op::BoolAnd, false), (Op::BoolOr, true)] {
        let mut p = project(op, Bool(first), Some(Bool(true)));
        p.graph
            .nodes
            .push(node("one", Op::Constant(Number(1.)), &[]));
        p.graph
            .nodes
            .push(node("denominator", Op::Constant(Number(0.)), &[]));
        p.graph
            .nodes
            .push(node("ratio", Op::Divide, &["one", "denominator"]));
        *p.graph.nodes.iter_mut().find(|n| n.id == "b").unwrap() =
            node("b", Op::Greater, &["ratio", "one"]);
        let mut started = false;
        let error = debug_project(&p, &mut |event| {
            started |= event.node.id == "logic";
            Ok(())
        })
        .unwrap_err();
        assert!(!started);
        assert_eq!(error, Diagnostic::new("DIV_ZERO", "ratio"));
        assert_eq!(run_project(&p, 4).unwrap_err(), error);
        p.graph
            .nodes
            .iter_mut()
            .find(|n| n.id == "denominator")
            .unwrap()
            .op = Op::Constant(Number(1.));
        let r = run_project(&p, 4).unwrap();
        let level = |id: &str| r.trace.iter().find(|n| n.id == id).unwrap().level;
        assert!(level("logic") > level("b"));
        assert_eq!(r.outputs["out"], Bool(first));
    }
}

#[test]
fn a_warning_does_not_imply_failure_or_turn_a_structure_into_a_boolean() {
    let warning = Warning::new("ADVISORY", "sensor").unwrap();
    let status = with_warnings(Ok(()), vec![warning]);
    assert_eq!(status.as_ref().unwrap().warnings.len(), 1);
    assert_eq!(
        eval(Op::BoolOr, Bool(status.is_err()), Some(Bool(false))).unwrap(),
        Bool(false)
    );
    let raw = br#"{
        "schema_version":2,"graph":{"nodes":[
            {"id":"warning","op":{"constant":{"status":false,"code":1}}},
            {"id":"stop","op":{"constant":false}},
            {"id":"test","op":"bool_or","inputs":["warning","stop"]}
        ]},"subgraphs":[],"layout":{}
    }"#;
    assert_eq!(Project::read(raw).unwrap_err().code, "JSON");
}

#[test]
fn integers_floats_and_strings_are_not_truth_values() {
    let expected = Diagnostic::new("TYPE", "logic");
    for (op, left) in [(Op::BoolAnd, 0xac), (Op::BoolXor, 0xaa), (Op::BoolOr, 1)] {
        assert_eq!(
            eval(op, scalar(Kind::U8, left), Some(scalar(Kind::U8, 15))).unwrap_err(),
            expected
        );
    }
    for x in [
        scalar(Kind::U8, 1),
        scalar(Kind::U16, 1),
        Number(0.),
        Number(1.),
        Value::Text("true".into()),
    ] {
        assert_eq!(eval(Op::BoolNot, x.clone(), None).unwrap_err(), expected);
        assert_eq!(
            eval(Op::BoolOr, Bool(false), Some(x)).unwrap_err(),
            expected
        );
    }
}

#[test]
fn bit_operations_reject_nonintegers_and_incompatible_integer_types() {
    use Kind::*;
    for x in [Bool(true), Number(1.), scalar(F32, 1)] {
        assert_eq!(eval(Op::BitNot, x.clone(), None).unwrap_err().code, "TYPE");
        for op in [Op::BitAnd, Op::BitXor] {
            assert_eq!(
                eval(op, x.clone(), Some(x.clone())).unwrap_err().code,
                "TYPE"
            );
        }
    }
    for (a, b) in [(I8, U8), (U8, U16), (I64, I32), (U64, I64)] {
        for op in [Op::BitAnd, Op::BitXor] {
            assert_eq!(
                eval(op, scalar(a, 1), Some(scalar(b, 1))).unwrap_err(),
                Diagnostic::new("TYPE", "logic")
            );
        }
    }
}

#[test]
fn each_op_checks_arity_and_requires_v2() {
    for op in [
        Op::BoolAnd,
        Op::BoolOr,
        Op::BoolXor,
        Op::BoolNot,
        Op::BitAnd,
        Op::BitXor,
        Op::BitNot,
    ] {
        let unary = matches!(op, Op::BoolNot | Op::BitNot);
        let mut p = project(op, Bool(true), unary.then_some(Bool(false)));
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", "logic")
        );
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "logic")
        );
    }
}
