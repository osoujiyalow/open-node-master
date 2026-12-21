//! TYP-006. Preserve integer width and sign without a floating-point conversion.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Type, Value, validate_project};
use onm_engine::run_project;

const EXAMPLE: &str = include_str!("../../../examples/fixed_point.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn project(dtype: Kind, raw: &str, fraction_bits: u8) -> Project {
    let mut p = sample();
    node(&mut p, "raw").op = Op::Constant(Value::Typed(Scalar {
        dtype,
        value: raw.into(),
    }));
    node(&mut p, "fixed").op = Op::FixedPoint { fraction_bits };
    p
}

fn fixed(dtype: Kind, fraction_bits: u8, raw: &str, decimal: &str) -> Value {
    Value::Fixed {
        dtype,
        fraction_bits,
        raw: raw.into(),
        decimal: decimal.into(),
    }
}

#[test]
fn signed_and_unsigned_examples_survive_round_trip_and_parallel_execution() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        let out = run_project(&p, jobs).unwrap().outputs;
        assert_eq!(out["signed"], fixed(Kind::I8, 2, "-5", "-1.25"));
        assert_eq!(out["unsigned"], fixed(Kind::U8, 2, "255", "63.75"));
    }
}

#[test]
fn out_of_range_raw_values_never_wrap_or_saturate() {
    for (dtype, raw) in [
        (Kind::I8, "128"),
        (Kind::I8, "255"),
        (Kind::I8, "-129"),
        (Kind::U8, "-1"),
        (Kind::U8, "256"),
        (Kind::I64, "-9223372036854775809"),
        (Kind::U64, "18446744073709551616"),
    ] {
        assert_eq!(
            validate_project(&project(dtype, raw, 2)).unwrap_err(),
            Diagnostic::new("NUM_RANGE", "raw")
        );
    }
}

#[test]
fn all_integer_widths_accept_zero_to_width_minus_one_fraction_bits() {
    use Kind::*;
    for (dtype, width, raw, scaled) in [
        (I8, 8, "-128", "-1"),
        (U8, 8, "192", "1.5"),
        (I16, 16, "-32768", "-1"),
        (U16, 16, "49152", "1.5"),
        (I32, 32, "-2147483648", "-1"),
        (U32, 32, "3221225472", "1.5"),
        (I64, 64, "-9223372036854775808", "-1"),
        (U64, 64, "13835058055282163712", "1.5"),
    ] {
        for (fraction_bits, decimal) in [(0, raw), (width - 1, scaled)] {
            let p = project(dtype, raw, fraction_bits);
            let out = run_project(&p, 1).unwrap().outputs;
            assert_eq!(
                out["signed"].ty(),
                Type::Fixed {
                    dtype,
                    fraction_bits
                }
            );
            assert_eq!(out["signed"], fixed(dtype, fraction_bits, raw, decimal));
        }
        for invalid in [width, 255] {
            assert_eq!(
                validate_project(&project(dtype, raw, invalid)).unwrap_err(),
                Diagnostic::new("FIXED_BITS", "fixed")
            );
        }
    }
}

#[test]
fn exact_decimal_keeps_the_last_bit_and_removes_redundant_zeros() {
    for (dtype, raw, bits, canonical, decimal) in [
        (Kind::I16, "-000", 4, "0", "0"),
        (Kind::I16, "-0012", 3, "-12", "-1.5"),
        (Kind::U16, "+008", 3, "8", "1"),
        (
            Kind::U64,
            "18446744073709551615",
            0,
            "18446744073709551615",
            "18446744073709551615",
        ),
        (
            Kind::U64,
            "18446744073709551615",
            63,
            "18446744073709551615",
            "1.999999999999999999891579782751449556599254719913005828857421875",
        ),
        (
            Kind::I64,
            "-1",
            63,
            "-1",
            "-0.000000000000000000108420217248550443400745280086994171142578125",
        ),
        (
            Kind::I64,
            "9223372036854775807",
            63,
            "9223372036854775807",
            "0.999999999999999999891579782751449556599254719913005828857421875",
        ),
    ] {
        let p = project(dtype, raw, bits);
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["signed"], fixed(dtype, bits, canonical, decimal));
    }
}

#[test]
fn requires_one_integer_input_and_schema_two() {
    for bad in [
        Value::Number(2.),
        Value::Typed(Scalar {
            dtype: Kind::F32,
            value: "1".into(),
        }),
        Value::Bool(true),
        Value::Text("1".into()),
    ] {
        let mut p = sample();
        node(&mut p, "raw").op = Op::Constant(bad);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "fixed")
        );
    }
    for inputs in [vec![], vec!["raw".into(), "raw_u".into()]] {
        let mut p = sample();
        node(&mut p, "fixed").inputs = inputs;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", "fixed")
        );
    }
    let mut p = sample();
    p.graph.nodes.retain(|n| n.id == "fixed");
    p.schema_version = 1;
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("VERSION", "fixed")
    );
}

#[test]
fn precision_is_required_and_fixed_results_cannot_be_forged() {
    for bad in [
        "{}",
        r#"{"fraction_bits":"2"}"#,
        r#"{"fraction_bits":-1}"#,
        r#"{"fraction_bits":256}"#,
        r#"{"fraction_bits":1.5}"#,
    ] {
        let text = EXAMPLE.replace(r#"{"fraction_bits":2}"#, bad);
        assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    }
    let text = EXAMPLE.replace(
        r#"{"dtype":"i8","value":"-5"}"#,
        r#"{"dtype":"i8","fraction_bits":2,"raw":"-5","decimal":"-1.25"}"#,
    );
    assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    let mut p = sample();
    node(&mut p, "raw").op = Op::Constant(fixed(Kind::I8, 2, "-5", "-1.25"));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "raw")
    );
}

#[test]
fn fixed_results_are_not_unchecked_subgraph_inputs() {
    let mut p = sample();
    let mut param = node(&mut p, "raw").clone();
    param.op = Op::Param {
        index: 0,
        ty: Type::Fixed {
            dtype: Kind::I8,
            fraction_bits: 2,
        },
        default: None,
    };
    p.subgraphs.push(onm_core::Subgraph {
        id: "identity".into(),
        version: 1,
        output: "raw".into(),
        exports: vec![],
        stop: None,
        graph: onm_core::Graph { nodes: vec![param] },
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "raw")
    );
}
