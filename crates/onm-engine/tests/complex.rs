//! TYP-005, TYP-023 and NUM-022..023. Components retain independent precision and sign.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Type, Value, validate_project};
use onm_engine::{make_complex, run_project, split_complex};

const EXAMPLE: &str = include_str!("../../../examples/complex.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn inputs(a: Value, b: Value) -> Project {
    let mut p = sample();
    node(&mut p, "a").op = Op::Constant(a);
    node(&mut p, "b").op = Op::Constant(b);
    p
}

fn single(x: &str) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::F32,
        value: x.into(),
    })
}

fn pair(dtype: Kind, real: &str, imaginary: &str) -> Value {
    Value::Complex {
        dtype,
        real: real.into(),
        imaginary: imaginary.into(),
    }
}

fn as_single(value: &Value) -> f32 {
    let Value::Typed(s) = value else {
        panic!("expected a typed f32")
    };
    assert_eq!(s.dtype, Kind::F32);
    s.value.parse().unwrap()
}

fn as_double(value: &Value) -> f64 {
    let Value::Number(x) = value else {
        panic!("expected f64")
    };
    *x
}

#[test]
fn example_keeps_component_order_and_evaluates_split_once_per_run() {
    let p = sample();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(reopened.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["z"], pair(Kind::F64, "3", "-4"));
        assert_eq!(r.outputs["real"], Value::Number(3.));
        assert_eq!(r.outputs["imaginary"], Value::Number(-4.));
        assert_eq!(r.trace.iter().filter(|m| m.id == "split").count(), 1);
    }
}

#[test]
fn f32_round_trip_preserves_signed_zero_and_subnormal_bits() {
    for (a, b) in [
        (-0.0_f32, 2.5_f32),
        (f32::from_bits(1), -0.),
        (-f32::MAX, f32::MAX),
    ] {
        let p = inputs(single(&a.to_string()), single(&b.to_string()));
        let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
        let out = run_project(&reopened, 4).unwrap().outputs;
        assert_eq!(out["z"].ty(), Type::Complex(Kind::F32));
        assert_eq!(as_single(&out["real"]).to_bits(), a.to_bits());
        assert_eq!(as_single(&out["imaginary"]).to_bits(), b.to_bits());
    }
}

#[test]
fn mixed_components_round_at_input_precision_then_widen_to_f64() {
    let wide = 16_777_217.;
    for (a, b, x, y) in [
        (
            single("16777217"),
            Value::Number(wide),
            16_777_216.0_f64,
            wide,
        ),
        (Value::Number(-0.), single("0.1"), -0., f64::from(0.1_f32)),
    ] {
        let out = run_project(&inputs(a, b), 1).unwrap().outputs;
        assert_eq!(out["z"].ty(), Type::Complex(Kind::F64));
        assert_eq!(as_double(&out["real"]).to_bits(), x.to_bits());
        assert_eq!(as_double(&out["imaginary"]).to_bits(), y.to_bits());
    }
}

#[test]
fn runtime_nonfinite_components_do_not_contaminate_the_other_axis() {
    let z = make_complex(&Value::Number(3.), &Value::Number(f64::NAN)).unwrap();
    assert_eq!(z, pair(Kind::F64, "3", "NaN"));
    let (a, b) = split_complex(&z).unwrap();
    assert_eq!(a, Value::Number(3.));
    assert!(as_double(&b).is_nan());
    let z = make_complex(&Value::Number(f64::NEG_INFINITY), &Value::Number(-0.)).unwrap();
    let (a, b) = split_complex(&z).unwrap();
    assert_eq!(a, Value::Number(f64::NEG_INFINITY));
    assert_eq!(as_double(&b).to_bits(), (-0.0_f64).to_bits());
    let z = make_complex(&single("NaN"), &single("inf")).unwrap();
    let (a, b) = split_complex(&z).unwrap();
    assert!(as_single(&a).is_nan());
    assert_eq!(as_single(&b), f32::INFINITY);
    assert_eq!(
        split_complex(&pair(Kind::F64, "invalid", "3")),
        Err("NUM_RANGE")
    );
    assert_eq!(split_complex(&pair(Kind::I8, "3", "4")), Err("TYPE"));
}

#[test]
fn graph_constants_do_not_bypass_the_runtime_constructor_or_finite_check() {
    for bad in [Value::Number(f64::INFINITY), single("NaN")] {
        let p = inputs(bad, Value::Number(0.));
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("NON_FINITE", "a")
        );
    }
    let p = inputs(pair(Kind::F64, "3", "-4"), Value::Number(0.));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "a")
    );
    let raw = EXAMPLE.replace(
        r#"{"constant":3}"#,
        r#"{"constant":{"dtype":"f64","real":"3","imaginary":"-4"}}"#,
    );
    assert_eq!(Project::read(raw.as_bytes()).unwrap_err().code, "JSON");
}

#[test]
fn unsupported_extended_precision_is_never_silently_narrowed() {
    for operation in [
        r#"{"constant":{"dtype":"f128","real":"1","imaginary":"0"}}"#,
        r#"{"param":{"ty":{"complex":"extended"},"index":0}}"#,
        r#"{"make_complex":{"dtype":"f80"}}"#,
    ] {
        let raw = EXAMPLE.replace(r#"{"constant":3}"#, operation);
        assert_eq!(
            Project::read(raw.as_bytes()).unwrap_err().code,
            "UNSUPPORTED_TYPE",
            "{operation}"
        );
    }
}

#[test]
fn integer_components_and_wrong_port_bindings_are_rejected() {
    let int = Value::Typed(Scalar {
        dtype: Kind::I8,
        value: "3".into(),
    });
    for (a, b) in [(int.clone(), single("2.5")), (Value::Number(1.), int)] {
        assert_eq!(make_complex(&a, &b), Err("TYPE"));
        assert_eq!(
            validate_project(&inputs(a, b)).unwrap_err(),
            Diagnostic::new("TYPE", "make")
        );
    }
    for (port, source) in [("imaginary", "make"), ("real", "split"), ("other", "split")] {
        let mut p = sample();
        let tap = node(&mut p, "imaginary_port");
        tap.op = Op::Port { id: port.into() };
        tap.inputs = vec![source.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "imaginary_port")
        );
    }
    let mut p = sample();
    node(&mut p, "split").inputs = vec!["a".into()];
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "split")
    );
}

#[test]
fn construction_and_split_are_version_two_only_with_fixed_arity() {
    for id in ["make", "split"] {
        let mut p = sample();
        node(&mut p, id).inputs.pop();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", id)
        );
        p.graph.nodes.retain(|n| n.id == id);
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", id)
        );
    }
}

#[test]
fn complex_values_cannot_be_declared_as_unchecked_subgraph_parameters() {
    let mut p = sample();
    let mut parameter = node(&mut p, "a").clone();
    parameter.op = Op::Param {
        index: 0,
        ty: Type::Complex(Kind::F64),
        default: None,
    };
    p.subgraphs.push(onm_core::Subgraph {
        id: "identity".into(),
        version: 1,
        output: "a".into(),
        exports: vec![],
        stop: None,
        graph: onm_core::Graph {
            nodes: vec![parameter],
        },
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "a")
    );
}
