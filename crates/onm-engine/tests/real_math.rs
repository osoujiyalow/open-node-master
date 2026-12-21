//! NUM-010..017. Real-valued operations use f64 and radians.
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar,
    TrigFunction::{self, Acos, Asin, Atan},
    Value, validate_project,
};
use onm_engine::{debug_project, run_project, run_project_detailed};
use std::f64::consts::{E, FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

const EXAMPLE: &str = include_str!("../../../examples/real_math.onm");

fn inverse(function: TrigFunction) -> Op {
    Op::InverseTrig { function }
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

fn project(op: Op, args: &[f64]) -> Project {
    let ids = &["x", "y", "extra"][..args.len()];
    let mut nodes = Vec::new();
    for (&id, &x) in ids.iter().zip(args) {
        nodes.push(node(id, Op::Constant(Value::Number(x)), &[]));
    }
    nodes.push(node("math", op, ids));
    nodes.push(node("out", Op::Display, &["math"]));
    Project {
        schema_version: 2,
        graph: Graph { nodes },
        layout: Default::default(),
        subgraphs: vec![],
    }
}

fn number(v: &Value) -> f64 {
    let Value::Number(x) = v else {
        panic!("Expected f64, got {v:?}")
    };
    *x
}

fn eval(op: Op, args: &[f64]) -> Result<f64, Diagnostic> {
    Ok(number(&run_project(&project(op, args), 1)?.outputs["out"]))
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} expected {expected} ± {tolerance}"
    );
}

#[test]
fn example_preserves_explicit_and_omitted_bases_after_reopen() {
    let p = Project::read(EXAMPLE.as_bytes()).unwrap();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
    for (id, expected) in [
        ("power_out", 8.),
        ("sqrt_out", SQRT_2),
        ("ln_out", 0.),
        ("exp_out", E),
        ("sin_out", FRAC_1_SQRT_2),
        ("cos_out", FRAC_1_SQRT_2),
        ("tan_out", 1.),
        ("inverse_out", FRAC_PI_2),
    ] {
        close(number(&out[id]), expected, 1e-15);
    }
    close(number(&out["log_out"]), 3., 1e-12);
}

#[test]
fn powers_use_the_real_domain_and_distinguish_overflow() {
    for (x, y, result) in [
        (-2., 3., -8.),
        (-2., -3., -0.125),
        (0., 2., 0.),
        (2., 0., 1.),
    ] {
        close(eval(Op::Power, &[x, y]).unwrap(), result, 1e-15);
    }
    for (x, y) in [(-2., 0.5), (0., 0.), (-0., -2.), (-1., -0.25)] {
        assert_eq!(
            eval(Op::Power, &[x, y]),
            Err(Diagnostic::new("DOMAIN", "math"))
        );
    }
    assert_eq!(
        eval(Op::Power, &[2., 1024.]),
        Err(Diagnostic::new("NUM_RANGE", "math"))
    );
}

#[test]
fn square_root_and_exponential_produce_positive_zero_at_the_lower_boundary() {
    close(eval(Op::Sqrt, &[2.]).unwrap(), SQRT_2, 1e-15);
    for x in [-0., 0.] {
        assert_eq!(eval(Op::Sqrt, &[x]).unwrap().to_bits(), 0);
    }
    assert_eq!(
        eval(Op::Sqrt, &[-1.]),
        Err(Diagnostic::new("DOMAIN", "math"))
    );
    assert_eq!(eval(Op::Exp, &[0.]), Ok(1.));
    close(eval(Op::Exp, &[1.]).unwrap(), E, 1e-15);
    assert_eq!(eval(Op::Exp, &[-1000.]).unwrap().to_bits(), 0);
    assert_eq!(
        eval(Op::Exp, &[1000.]),
        Err(Diagnostic::new("NUM_RANGE", "math"))
    );
}

#[test]
fn logarithm_uses_natural_base_only_when_missing() {
    close(eval(Op::Log, &[E]).unwrap(), 1., 1e-15);
    assert_eq!(eval(Op::Log, &[1.]), Ok(0.));
    close(eval(Op::Log, &[8., 2.]).unwrap(), 3., 1e-12);
    close(eval(Op::Log, &[8., 0.5]).unwrap(), -3., 1e-12);
    for args in [
        &[0.][..],
        &[-1.],
        &[-0., 2.],
        &[8., 1.],
        &[8., 0.],
        &[8., -2.],
    ] {
        assert_eq!(eval(Op::Log, args), Err(Diagnostic::new("DOMAIN", "math")));
    }
}

#[test]
fn signed_angles_are_radians_and_finite_tangent_is_not_clipped() {
    for (op, angle, expected) in [
        (Op::Sin, -FRAC_PI_2, -1.),
        (Op::Sin, PI, 0.),
        (Op::Cos, 0., 1.),
        (Op::Cos, FRAC_PI_2, 0.),
        (Op::Tan, FRAC_PI_4, 1.),
        (Op::Tan, -FRAC_PI_4, -1.),
    ] {
        close(eval(op, &[angle]).unwrap(), expected, 1e-15);
    }
    let near_pole = eval(Op::Tan, &[FRAC_PI_2]).unwrap();
    assert!(near_pole.is_finite() && near_pole > 1e15);
}

#[test]
fn principal_inverse_angles_include_endpoints_without_clipping_outside_values() {
    for (function, x, expected) in [
        (Asin, 1., FRAC_PI_2),
        (Asin, -1., -FRAC_PI_2),
        (Acos, -1., PI),
        (Acos, 1., 0.),
        (Atan, 1., FRAC_PI_4),
        (Atan, -1., -FRAC_PI_4),
    ] {
        close(eval(inverse(function), &[x]).unwrap(), expected, 1e-15);
    }
    for function in [Asin, Acos] {
        for x in [1.01, 1.0001, 1. + f64::EPSILON, -1. - f64::EPSILON] {
            assert_eq!(
                eval(inverse(function), &[x]),
                Err(Diagnostic::new("DOMAIN", "math"))
            );
        }
    }
    assert!(eval(inverse(Atan), &[2.]).unwrap() > FRAC_PI_4);
}

#[test]
fn invalid_values_do_not_reach_displays_and_independent_failures_are_ordered() {
    let mut p = project(Op::Sqrt, &[-1.]);
    p.graph
        .nodes
        .push(node("huge", Op::Constant(Value::Number(1000.)), &[]));
    p.graph.nodes.push(node("overflow", Op::Exp, &["huge"]));
    let mut displayed = false;
    let err = debug_project(&p, &mut |e| {
        displayed |= matches!(e.node.op, Op::Display);
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("DOMAIN", "math"));
    assert!(!displayed);
    for jobs in [1, 4] {
        let failure = run_project_detailed(&p, jobs).unwrap_err();
        assert_eq!(failure.primary, err);
        assert_eq!(failure.related, [Diagnostic::new("NUM_RANGE", "overflow")]);
    }
}

#[test]
fn every_input_requires_finite_f64_and_every_operation_requires_v2() {
    for (op, arity) in [
        (Op::Power, 2),
        (Op::Log, 1),
        (Op::Log, 2),
        (Op::Sqrt, 1),
        (Op::Exp, 1),
        (Op::Sin, 1),
        (Op::Cos, 1),
        (Op::Tan, 1),
        (inverse(Asin), 1),
        (inverse(Acos), 1),
        (inverse(Atan), 1),
    ] {
        let args = &[1., 2.][..arity];
        for slot in 0..arity {
            for dtype in [Kind::I8, Kind::F32] {
                let mut p = project(op.clone(), args);
                p.graph.nodes[slot].op = Op::Constant(Value::Typed(Scalar {
                    dtype,
                    value: "1".into(),
                }));
                assert_eq!(
                    validate_project(&p).unwrap_err(),
                    Diagnostic::new("TYPE", "math")
                );
            }
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut data = args.to_vec();
                data[slot] = bad;
                assert_eq!(eval(op.clone(), &data).unwrap_err().code, "NON_FINITE");
            }
        }
        let mut p = project(op.clone(), args);
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "math")
        );
        for wrong in [&[][..], &[1., 2., 3.]] {
            assert_eq!(eval(op.clone(), wrong).unwrap_err().code, "ARITY");
        }
    }
}

#[test]
fn inverse_function_is_required_and_uses_exact_names() {
    for (name, expected) in [("asin", FRAC_PI_2), ("acos", 0.), ("atan", FRAC_PI_4)] {
        let raw = EXAMPLE.replace("asin", name);
        let p = Project::read(raw.as_bytes()).unwrap();
        close(
            number(&run_project(&p, 1).unwrap().outputs["inverse_out"]),
            expected,
            1e-15,
        );
    }
    for raw in [
        "{}",
        r#"{"function":"ASIN"}"#,
        r#"{"function":"sin"}"#,
        r#"{"function":0}"#,
    ] {
        let json = EXAMPLE.replace(r#"{"function":"asin"}"#, raw);
        assert_eq!(Project::read(json.as_bytes()).unwrap_err().code, "JSON");
    }
}
