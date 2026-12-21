//! NUM-006..009. Exact integral division, signed unary operations and f64 reciprocal.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project,
    QuotientRounding::{self, Floor, TowardZero},
    Scalar, Value, validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/div_rem.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn scalar(dtype: Kind, n: impl ToString) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: n.to_string(),
    })
}

fn division(rounding: QuotientRounding, a: Value, b: Value) -> Project {
    let mut p = sample();
    p.graph.nodes.retain(|n| {
        matches!(
            n.id.as_str(),
            "a" | "b" | "divide" | "quotient" | "remainder_port" | "remainder"
        )
    });
    node(&mut p, "a").op = Op::Constant(a);
    node(&mut p, "b").op = Op::Constant(b);
    node(&mut p, "divide").op = Op::DivRem { rounding };
    p
}

fn unary(op: Op, x: Value) -> Result<Value, Diagnostic> {
    let mut p = sample();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "x" | "reciprocal" | "inverse"));
    node(&mut p, "x").op = Op::Constant(x);
    node(&mut p, "reciprocal").op = op;
    Ok(run_project(&p, 1)?.outputs.remove("inverse").unwrap())
}

#[test]
fn default_and_explicit_rounding_modes_survive_canonical_save() {
    for (options, mode, q, r) in [
        ("{}", TowardZero, -2, -1),
        (r#"{"rounding":"toward_zero"}"#, TowardZero, -2, -1),
        (r#"{"rounding":"floor"}"#, Floor, -3, 2),
    ] {
        let raw = EXAMPLE.replace(r#""div_rem":{}"#, &format!(r#""div_rem":{options}"#));
        let mut p = Project::read(raw.as_bytes()).unwrap();
        assert_eq!(node(&mut p, "divide").op, Op::DivRem { rounding: mode });
        let bytes = p.to_v2_bytes().unwrap();
        let reopened = Project::read(&bytes).unwrap();
        assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
        let result = run_project(&p, 1).unwrap();
        assert_eq!(result.trace.iter().filter(|m| m.id == "divide").count(), 1);
        let out = result.outputs;
        assert_eq!(out["quotient"], scalar(Kind::I8, q));
        assert_eq!(out["remainder"], scalar(Kind::I8, r));
        assert_eq!(out["negated"], scalar(Kind::I8, 7));
        assert_eq!(out["magnitude"], scalar(Kind::I8, 7));
        assert_eq!(out["inverse"], Value::Number(-0.25));
        assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
    }
}

#[test]
fn both_outputs_share_the_promoted_integer_type_and_reconstruct_the_dividend() {
    use Kind::*;
    for (a, ak, b, bk, mode, dtype, q, r) in [
        (7_i128, U8, -3_i128, I8, TowardZero, I16, -2_i128, 1_i128),
        (7, U8, -3, I8, Floor, I16, -3, -2),
        (-7, I8, -3, I8, Floor, I8, 2, -1),
        (-6, I8, 3, U8, Floor, I16, -2, 0),
        (-128, I8, -1, I16, TowardZero, I16, 128, 0),
        (
            i128::from(u64::MAX),
            U64,
            2,
            U64,
            Floor,
            U64,
            i128::from(i64::MAX),
            1,
        ),
    ] {
        assert_eq!(a, b * q + r);
        let p = division(mode, scalar(ak, a), scalar(bk, b));
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["quotient"], scalar(dtype, q));
        assert_eq!(out["remainder"], scalar(dtype, r));
    }
}

#[test]
fn division_failure_publishes_neither_output() {
    use Kind::*;
    for mode in [TowardZero, Floor] {
        for (dtype, a, b, code) in [
            (I8, -128_i64, -1, "NUM_RANGE"),
            (I64, i64::MIN, -1, "NUM_RANGE"),
            (I8, -7, 0, "DIV_ZERO"),
        ] {
            let p = division(mode, scalar(dtype, a), scalar(dtype, b));
            let mut published = false;
            let failure = debug_project(&p, &mut |e| {
                published |= matches!(e.node.op, Op::Display | Op::Port { .. })
                    || (e.node.id == "divide" && e.output.is_some());
                Ok(())
            })
            .unwrap_err();
            assert_eq!(failure, Diagnostic::new(code, "divide"));
            assert!(!published);
            assert_eq!(run_project(&p, 4).unwrap_err(), failure);
        }
    }
}

#[test]
fn integer_sign_operations_never_widen_or_wrap() {
    use Kind::*;
    assert_eq!(unary(Op::Negate, scalar(I8, -5)).unwrap(), scalar(I8, 5));
    assert_eq!(
        unary(Op::Absolute, scalar(I16, -42)).unwrap(),
        scalar(I16, 42)
    );
    for (dtype, min) in [
        (I8, -128),
        (I16, -32768),
        (I32, i64::from(i32::MIN)),
        (I64, i64::MIN),
    ] {
        for op in [Op::Negate, Op::Absolute] {
            assert_eq!(unary(op, scalar(dtype, min)).unwrap_err().code, "NUM_RANGE");
        }
    }
    for (dtype, max) in [(U32, u64::from(u32::MAX)), (U64, u64::MAX)] {
        let x = scalar(dtype, max);
        assert_eq!(unary(Op::Absolute, x.clone()).unwrap(), x);
        assert_eq!(unary(Op::Negate, x).unwrap_err().code, "TYPE");
    }
}

#[test]
fn float_sign_operations_preserve_precision_and_handle_signed_zero() {
    for (op, x, expected) in [
        (Op::Negate, 0., -0.0_f64),
        (Op::Negate, -0., 0.),
        (Op::Absolute, -0., 0.),
    ] {
        let Value::Number(actual) = unary(op, Value::Number(x)).unwrap() else {
            panic!()
        };
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
    assert_eq!(
        unary(Op::Negate, scalar(Kind::F32, "0")).unwrap(),
        scalar(Kind::F32, "-0")
    );
    assert_eq!(
        unary(Op::Absolute, scalar(Kind::F32, "-0")).unwrap(),
        scalar(Kind::F32, "0")
    );
    for op in [Op::Negate, Op::Absolute, Op::Reciprocal] {
        for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(
                unary(op.clone(), Value::Number(x)).unwrap_err().code,
                "NON_FINITE"
            );
        }
    }
}

#[test]
fn reciprocal_is_f64_only_and_cannot_publish_infinity() {
    let reciprocal = |x| unary(Op::Reciprocal, Value::Number(x));
    assert_eq!(reciprocal(-4.).unwrap(), Value::Number(-0.25));
    assert_eq!(reciprocal(0.25).unwrap(), Value::Number(4.));
    for zero in [0., -0.] {
        assert_eq!(reciprocal(zero).unwrap_err().code, "DIV_ZERO");
    }
    assert_eq!(
        reciprocal(f64::from_bits(1)).unwrap_err().code,
        "NON_FINITE"
    );
    for kind in [Kind::I8, Kind::F32] {
        assert_eq!(
            unary(Op::Reciprocal, scalar(kind, 4)).unwrap_err().code,
            "TYPE"
        );
    }
}

#[test]
fn division_rejects_incompatible_types_rounding_and_unrelated_ports() {
    use Kind::*;
    for (a, b, code) in [
        (scalar(I64, 7), scalar(U64, 3), "PROMOTION"),
        (scalar(F32, 7), scalar(I8, 3), "TYPE"),
        (scalar(I8, 7), Value::Number(3.), "TYPE"),
    ] {
        let p = division(TowardZero, a, b);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new(code, "divide")
        );
    }
    for (id, source) in [("other", "divide"), ("remainder", "a")] {
        let mut p = sample();
        let port = node(&mut p, "remainder_port");
        port.op = Op::Port { id: id.into() };
        port.inputs = vec![source.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "remainder_port")
        );
    }
    for bad in [r#""ceiling""#, "null", "0", r#"{"floor":null}"#] {
        let raw = EXAMPLE.replace(
            r#""div_rem":{}"#,
            &format!(r#""div_rem":{{"rounding":{bad}}}"#),
        );
        assert_eq!(Project::read(raw.as_bytes()).unwrap_err().code, "JSON");
    }
}

#[test]
fn every_operation_checks_arity_and_requires_schema_two() {
    for id in ["divide", "negate", "absolute", "reciprocal"] {
        let mut p = sample();
        p.graph.nodes.retain(|n| n.id == id);
        node(&mut p, id).inputs.clear();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", id)
        );
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", id)
        );
    }
}
