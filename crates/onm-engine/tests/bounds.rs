//! LOG-007 through LOG-009. The two select inputs are ordinary data dependencies.
use onm_core::Value::{Bool, Number, Text};
use onm_core::{Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Value, validate_project};
use onm_engine::{debug_project, run_project, run_project_detailed};

const EXAMPLE: &str = include_str!("../../../examples/bounds.onm");

fn range(include_lower: bool, include_upper: bool) -> Op {
    Op::InRange {
        include_lower,
        include_upper,
    }
}

fn scalar(dtype: Kind, value: &str) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: value.into(),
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

fn project(op: Op, a: Value, b: Value, c: Value) -> Project {
    Project {
        schema_version: 2,
        subgraphs: vec![],
        layout: Default::default(),
        graph: Graph {
            nodes: vec![
                node("a", Op::Constant(a), &[]),
                node("b", Op::Constant(b), &[]),
                node("c", Op::Constant(c), &[]),
                node("test", op, &["a", "b", "c"]),
                node("out", Op::Display, &["test"]),
            ],
        },
    }
}

fn evaluate(op: Op, a: Value, b: Value, c: Value) -> Result<Value, Diagnostic> {
    Ok(run_project(&project(op, a, b, c), 1)?
        .outputs
        .remove("out")
        .unwrap())
}

#[test]
fn default_inclusion_and_individual_flags_round_trip() {
    for (settings, lower, upper) in [
        ("{}", true, true),
        (r#"{"include_lower":false}"#, false, true),
        (r#"{"include_upper":false}"#, true, false),
    ] {
        let json = EXAMPLE.replace(r#""in_range":{}"#, &format!(r#""in_range":{settings}"#));
        let p = Project::read(json.as_bytes()).unwrap();
        let range_node = p.graph.nodes.iter().find(|n| n.id == "range").unwrap();
        assert_eq!(range_node.op, range(lower, upper));
        let inside = upper; // x matches the upper endpoint in this example.
        let bytes = p.to_v2_bytes().unwrap();
        let reopened = Project::read(&bytes).unwrap();
        assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["inside"], Bool(inside));
        assert_eq!(out["limited"], Number(5.));
        assert_eq!(out["chosen"], Number(if inside { 7. } else { 9. }));
        assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
    }
}

#[test]
fn each_endpoint_is_independent_and_equal_bounds_require_both_flags() {
    for lower in [false, true] {
        for upper in [false, true] {
            for (x, lo, yes) in [
                (1., 2., false),
                (2., 2., lower),
                (3., 2., true),
                (5., 2., upper),
                (5., 5., lower && upper),
                (6., 2., false),
            ] {
                assert_eq!(
                    evaluate(range(lower, upper), Number(x), Number(lo), Number(5.)).unwrap(),
                    Bool(yes)
                );
            }
        }
    }
}

#[test]
fn clamp_handles_closed_and_singleton_intervals() {
    for (x, lo, hi, expected) in [
        (-2., 0., 10., 0.),
        (4., 0., 10., 4.),
        (11., 0., 10., 10.),
        (9., 3., 3., 3.),
        (6., 0., 5., 5.),
    ] {
        assert_eq!(
            evaluate(Op::Clamp, Number(x), Number(lo), Number(hi)).unwrap(),
            Number(expected)
        );
    }
}

#[test]
fn reversed_bounds_fail_before_display_or_selection() {
    let mut p = Project::read(EXAMPLE.as_bytes()).unwrap();
    p.graph.nodes.iter_mut().find(|n| n.id == "lo").unwrap().op = Op::Constant(Number(10.));
    let mut downstream = false;
    let err = debug_project(&p, &mut |e| {
        downstream |= matches!(e.node.op, Op::Display | Op::Select);
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("INVALID_BOUNDS", "limit"));
    assert!(!downstream);
    for jobs in [1, 4] {
        let failure = run_project_detailed(&p, jobs).unwrap_err();
        assert_eq!(failure.primary, err);
        assert_eq!(
            failure.related,
            [Diagnostic::new("INVALID_BOUNDS", "range")]
        );
    }
}

#[test]
fn common_type_is_selected_from_all_three_operands_at_once() {
    use Kind::*;
    assert_eq!(I16.common_three(U16, F32), Ok(F32));
    assert_eq!(I32.common_three(U32, F32), Ok(F64));
    for (x, lo, hi) in [(I16, U16, F32), (U16, F32, I16), (F32, I16, U16)] {
        let args = |op| evaluate(op, scalar(x, "4"), scalar(lo, "2"), scalar(hi, "5")).unwrap();
        assert_eq!(args(Op::Clamp), scalar(F32, "4"));
        assert_eq!(args(range(true, true)), Bool(true));
    }
    assert_eq!(
        evaluate(
            Op::Clamp,
            scalar(I32, "-1"),
            scalar(U32, "0"),
            scalar(F32, "10")
        )
        .unwrap(),
        Number(0.)
    );
    let lo = "18446744073709551614";
    let hi = "18446744073709551615";
    assert_eq!(
        evaluate(
            Op::Clamp,
            scalar(U64, hi),
            scalar(U64, "0"),
            scalar(U64, lo)
        )
        .unwrap(),
        scalar(U64, lo)
    );
    assert_eq!(
        evaluate(
            range(true, true),
            scalar(U64, hi),
            scalar(U64, "0"),
            scalar(U64, lo)
        )
        .unwrap(),
        Bool(false)
    );
    for op in [range(true, true), Op::Clamp] {
        assert_eq!(
            evaluate(op, scalar(I64, "1"), scalar(U64, "0"), scalar(U8, "2"))
                .unwrap_err()
                .code,
            "PROMOTION"
        );
    }
}

#[test]
fn select_promotes_both_numeric_choices_and_preserves_compatible_text() {
    for (flag, chosen) in [(true, 7.), (false, 9.)] {
        assert_eq!(
            evaluate(Op::Select, Bool(flag), Number(7.), Number(9.)).unwrap(),
            Number(chosen)
        );
        let promoted = evaluate(
            Op::Select,
            Bool(flag),
            scalar(Kind::I8, "-1"),
            scalar(Kind::U8, "255"),
        )
        .unwrap();
        assert_eq!(promoted, scalar(Kind::I16, if flag { "-1" } else { "255" }));
    }
    let value = Text("か\u{3099}😀".into());
    assert_eq!(
        evaluate(Op::Select, Bool(false), Text("が".into()), value.clone()).unwrap(),
        value
    );
    assert_eq!(
        evaluate(
            Op::Select,
            Bool(true),
            scalar(Kind::I64, "7"),
            scalar(Kind::U64, "9")
        )
        .unwrap_err()
        .code,
        "PROMOTION"
    );
}

#[test]
fn even_the_unselected_input_must_finish_successfully() {
    for (condition, unused) in [(true, "c"), (false, "b")] {
        let mut p = project(Op::Select, Bool(condition), Number(7.), Number(9.));
        p.graph
            .nodes
            .push(node("one", Op::Constant(Number(1.)), &[]));
        p.graph
            .nodes
            .push(node("zero", Op::Constant(Number(0.)), &[]));
        let n = p.graph.nodes.iter_mut().find(|n| n.id == unused).unwrap();
        n.op = Op::Divide;
        n.inputs = vec!["one".into(), "zero".into()];
        let mut started = false;
        let err = debug_project(&p, &mut |event| {
            started |= event.node.id == "test";
            Ok(())
        })
        .unwrap_err();
        assert_eq!(err, Diagnostic::new("DIV_ZERO", unused));
        assert!(!started);
        assert_eq!(run_project(&p, 4).unwrap_err(), err);
    }
}

#[test]
fn bad_types_missing_inputs_and_v1_are_rejected_before_execution() {
    for (op, first) in [
        (range(true, true), Number(1.)),
        (Op::Clamp, Number(1.)),
        (Op::Select, Bool(true)),
    ] {
        let mut p = project(op, first, Number(0.), Text("10".into()));
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "test")
        );
        p.graph
            .nodes
            .iter_mut()
            .find(|n| n.id == "test")
            .unwrap()
            .inputs
            .pop();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", "test")
        );
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "test")
        );
    }
    assert_eq!(
        evaluate(Op::Select, Number(1.), Number(7.), Number(9.))
            .unwrap_err()
            .code,
        "TYPE"
    );
}

#[test]
fn select_reserves_only_the_chosen_tensor_before_dispatch() {
    // The decimal payload of f64::MAX fits once but not twice in 64 MiB.
    // Both branches still run, even when the empty tensor is selected.
    let fill = |length: &str| Op::TensorFill {
        shape: vec![length.into()],
    };
    for choose_heavy in [false, true] {
        let p = Project {
            schema_version: 2,
            subgraphs: vec![],
            layout: Default::default(),
            graph: Graph {
                nodes: vec![
                    node("condition", Op::Constant(Bool(choose_heavy)), &[]),
                    node("seed", Op::Constant(Number(f64::MAX)), &[]),
                    node("heavy", fill("110000"), &["seed"]),
                    node("empty", fill("0"), &["seed"]),
                    node("choose", Op::Select, &["condition", "heavy", "empty"]),
                    node("out", Op::Display, &["choose"]),
                ],
            },
        };
        let mut heavy_count = None;
        let mut empty_count = None;
        let mut started = false;
        let result = debug_project(&p, &mut |e| {
            match (e.node.id.as_str(), e.output) {
                ("heavy", Some(Value::Tensor(t))) => heavy_count = Some(t.data.values.len()),
                ("empty", Some(Value::Tensor(t))) => empty_count = Some(t.data.values.len()),
                ("choose", None) => started = true,
                _ => {}
            }
            Ok(())
        });
        assert_eq!((heavy_count, empty_count), (Some(110_000), Some(0)));
        if choose_heavy {
            assert_eq!(result.unwrap_err(), Diagnostic::new("LIMIT", "choose"));
            assert!(!started);
        } else {
            assert!(started);
            let r = result.unwrap();
            let Value::Tensor(output) = &r.outputs["out"] else {
                panic!()
            };
            assert_eq!(output.shape, ["0"]);
            assert_eq!(output.data.dtype, Kind::F64);
            assert!(output.data.values.is_empty());
        }
    }
}
