//! NUM-018..020 round the value while retaining the f64 output type.
use onm_core::{Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Value, validate_project};
use onm_engine::{debug_project, run_project};

const OPS: [Op; 3] = [Op::RoundEven, Op::Ceil, Op::Floor];

fn project(op: Op, value: Value) -> Project {
    let node = |id: &str, op, source: Option<&str>| Node {
        id: id.into(),
        label: String::new(),
        op,
        inputs: source.into_iter().map(String::from).collect(),
        after: vec![],
    };
    Project {
        schema_version: 2,
        subgraphs: vec![],
        layout: Default::default(),
        graph: Graph {
            nodes: vec![
                node("x", Op::Constant(value), None),
                node("round", op, Some("x")),
                node("out", Op::Display, Some("round")),
            ],
        },
    }
}

fn rounded(op: Op, x: f64) -> f64 {
    let result = run_project(&project(op, Value::Number(x)), 1).unwrap();
    let Value::Number(y) = result.outputs["out"] else {
        panic!("rounding changed the output type")
    };
    y
}

#[test]
fn example_preserves_f64_results_through_reopen_and_parallel_execution() {
    let p = Project::read(include_bytes!("../../../examples/rounding.onm")).unwrap();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out, run_project(&reopened, 4).unwrap().outputs);
    for (id, value) in [
        ("rounded_x", 2.),
        ("rounded_y", 4.),
        ("rounded_z", -2.),
        ("ceiling", -1.),
        ("floored", -2.),
    ] {
        assert_eq!(out[id], Value::Number(value));
    }
}

#[test]
fn ties_are_even_and_neighboring_values_are_not_ties() {
    for (middle, lower, tie, higher) in [(2.5_f64, 2., 2., 3.), (3.5, 3., 4., 4.)] {
        let below = f64::from_bits(middle.to_bits() - 1);
        let above = f64::from_bits(middle.to_bits() + 1);
        for (x, expected) in [(below, lower), (middle, tie), (above, higher)] {
            assert_eq!(rounded(Op::RoundEven, x), expected);
            assert_eq!(rounded(Op::RoundEven, -x), -expected);
        }
    }
    // At the end of the half-unit spacing range, the even neighbor is 2^52.
    let limit = 4_503_599_627_370_496.;
    assert_eq!(rounded(Op::RoundEven, limit - 0.5), limit);
}

#[test]
fn directed_rounding_handles_negative_fractions_and_subnormals() {
    let tiny = f64::from_bits(1);
    for (x, ceiling, floor) in [
        (1.2, 2., 1.),
        (-1.2, -1., -2.),
        (-2., -2., -2.),
        (tiny, 1., 0.),
        (-tiny, 0., -1.),
    ] {
        assert_eq!(rounded(Op::Ceil, x), ceiling);
        assert_eq!(rounded(Op::Floor, x), floor);
    }
}

#[test]
fn already_integral_values_keep_signed_zero_and_do_not_saturate() {
    for x in [0., -0., -2., 9_007_199_254_740_992., -f64::MAX, f64::MAX] {
        for op in OPS {
            assert_eq!(rounded(op, x).to_bits(), x.to_bits());
        }
    }
}

#[test]
fn nonfinite_input_is_rejected_before_scheduling() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for op in OPS {
            let p = project(op, Value::Number(x));
            let mut visits = 0;
            let err = debug_project(&p, &mut |_| {
                visits += 1;
                Ok(())
            })
            .unwrap_err();
            assert_eq!(err, Diagnostic::new("NON_FINITE", "x"));
            assert_eq!(visits, 0);
        }
    }
}

#[test]
fn no_implicit_integer_or_f32_cast_and_exactly_one_input_in_schema_two() {
    for op in OPS {
        for dtype in [Kind::I64, Kind::U8, Kind::F32] {
            let p = project(
                op.clone(),
                Value::Typed(Scalar {
                    dtype,
                    value: "1".into(),
                }),
            );
            assert_eq!(
                validate_project(&p).unwrap_err(),
                Diagnostic::new("TYPE", "round")
            );
        }
        let mut p = project(op, Value::Number(1.));
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "round")
        );
        p.schema_version = 2;
        for inputs in [vec![], vec!["x".into(), "x".into()]] {
            p.graph.nodes[1].inputs = inputs;
            assert_eq!(
                validate_project(&p).unwrap_err(),
                Diagnostic::new("ARITY", "round")
            );
        }
    }
}
