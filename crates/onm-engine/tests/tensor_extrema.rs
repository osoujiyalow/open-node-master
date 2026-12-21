//! ARR-019. Values keep the element type. Positions are always zero-based u64.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Value, Vector, validate_project};
use onm_engine::{debug_project, run_project, run_project_detailed};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/tensor_extrema.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn input(dtype: Kind, items: &[&str]) -> Project {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(Vector {
        dtype,
        values: items.iter().map(|s| s.to_string()).collect(),
    }));
    node(&mut p, "array").op = Op::Reshape {
        shape: vec![items.len().to_string()],
    };
    p
}

fn scalar(dtype: Kind, text: &str) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: text.into(),
    })
}

fn index(i: u64) -> Value {
    scalar(Kind::U64, &i.to_string())
}

#[test]
fn example_selects_first_ties_and_serves_all_ports_with_one_evaluation() {
    let p = sample();
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(reopened.to_v2_bytes().unwrap(), p.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["max"], scalar(Kind::U8, "5"));
        assert_eq!(r.outputs["max_index"], index(0));
        assert_eq!(r.outputs["min"], scalar(Kind::U8, "1"));
        assert_eq!(r.outputs["min_index"], index(1));
        assert_eq!(r.trace.iter().filter(|m| m.id == "extrema").count(), 1);
    }
}

#[test]
fn singleton_and_sibling_results_do_not_share_ports() {
    let mut p = input(Kind::U8, &["7"]);
    let other = input(Kind::I16, &["2", "-9", "8", "-9", "8"]);
    for mut n in other.graph.nodes {
        n.id.insert_str(0, "other_");
        for source in &mut n.inputs {
            source.insert_str(0, "other_");
        }
        p.graph.nodes.push(n);
    }
    for jobs in [1, 4] {
        let out = run_project_detailed(&p, jobs).unwrap().outputs;
        assert_eq!(out["max"], scalar(Kind::U8, "7"));
        assert_eq!(out["min"], scalar(Kind::U8, "7"));
        assert_eq!(out["max_index"], index(0));
        assert_eq!(out["min_index"], index(0));
        assert_eq!(out["other_max"], scalar(Kind::I16, "8"));
        assert_eq!(out["other_min"], scalar(Kind::I16, "-9"));
        assert_eq!(out["other_max_index"], index(2));
        assert_eq!(out["other_min_index"], index(1));
    }
}

#[test]
fn both_extrema_retain_the_first_zero_sign() {
    for (first, next, sign) in [("-0.0", "+0.0", -0.0_f64), ("+0.0", "-0.0", 0.0)] {
        let p = input(Kind::F64, &[first, next]);
        let out = run_project(&p, 1).unwrap().outputs;
        for id in ["max", "min"] {
            let Value::Number(n) = out[id] else { panic!() };
            assert_eq!(n.to_bits(), sign.to_bits());
        }
        assert_eq!(out["max_index"], index(0));
        assert_eq!(out["min_index"], index(0));
    }
}

#[test]
fn f32_rounding_creates_ties_but_wide_integers_remain_distinct() {
    let p = input(
        Kind::F32,
        &["16777216", "16777217", "-16777216", "-16777217"],
    );
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["max"], scalar(Kind::F32, "16777216"));
    assert_eq!(out["min"], scalar(Kind::F32, "-16777216"));
    assert_eq!(out["max_index"], index(0));
    assert_eq!(out["min_index"], index(2));

    let (lo, hi) = ("18446744073709551614", "18446744073709551615");
    let p = input(Kind::U64, &[lo, hi, lo, hi]);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["max"], scalar(Kind::U64, hi));
    assert_eq!(out["min"], scalar(Kind::U64, lo));
    assert_eq!(out["max_index"], index(1));
    assert_eq!(out["min_index"], index(0));
}

#[test]
fn empty_input_has_no_result_or_port_reads() {
    let p = input(Kind::I8, &[]);
    let expected = Diagnostic::new("EMPTY_EXTREMA", "extrema");
    let mut downstream = false;
    let err = debug_project(&p, &mut |e| {
        downstream |= matches!(e.node.op, Op::Display | Op::Port { .. });
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, expected);
    assert!(!downstream);
    for jobs in [1, 4] {
        assert_eq!(run_project(&p, jobs).unwrap_err(), expected);
    }
    // A nonfinite typed literal is already invalid at the graph boundary.
    let invalid = input(Kind::F64, &["1", "NaN", "2", "NaN"]);
    assert_eq!(
        validate_project(&invalid).unwrap_err(),
        Diagnostic::new("NON_FINITE", "source index=1")
    );
}

#[test]
fn only_the_three_public_secondary_ids_are_available_directly() {
    for (source, port) in [
        ("extrema", "removed"),
        ("extrema", "max"),
        ("extrema", "unknown"),
        ("array", "min"),
        ("max_index_port", "min_index"),
    ] {
        let mut p = sample();
        let n = node(&mut p, "min_port");
        n.op = Op::Port { id: port.into() };
        n.inputs = vec![source.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "min_port")
        );
    }
}

#[test]
fn reject_matrix_raw_vector_missing_input_and_legacy_schema() {
    let mut p = sample();
    node(&mut p, "array").op = Op::Reshape {
        shape: vec!["2".into(), "2".into()],
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "extrema")
    );
    node(&mut p, "extrema").inputs = vec!["source".into()];
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "extrema")
    );
    node(&mut p, "source").op = Op::Constant(Value::Bool(true));
    p.graph.nodes.retain(|n| n.id != "array");
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "extrema")
    );
    node(&mut p, "extrema").inputs.clear();
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("ARITY", "extrema")
    );
    p.schema_version = 1;
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("VERSION", "extrema")
    );
}

#[test]
fn independent_empty_sequences_keep_both_diagnostics() {
    let mut p = input(Kind::F32, &[]);
    let mut next = node(&mut p, "extrema").clone();
    next.id = "second".into();
    p.graph.nodes.push(next);
    p.graph.nodes.reverse();
    for jobs in [1, 4] {
        let failure = run_project_detailed(&p, jobs).unwrap_err();
        assert_eq!(failure.primary, Diagnostic::new("EMPTY_EXTREMA", "extrema"));
        assert_eq!(
            failure.related,
            [Diagnostic::new("EMPTY_EXTREMA", "second")]
        );
    }
}
