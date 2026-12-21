//! ARR-011, ARR-015, ARR-016. Compare at the input precision and keep source spellings.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project, SortOrder, Tensor, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/tensor_order.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn vector(dtype: Kind, data: &[&str]) -> Vector {
    Vector {
        dtype,
        values: data.iter().map(|s| s.to_string()).collect(),
    }
}

fn tensor(dtype: Kind, data: &[&str]) -> Value {
    Value::Tensor(Tensor {
        shape: vec![data.len().to_string()],
        data: vector(dtype, data),
    })
}

fn input(dtype: Kind, data: &[&str]) -> Project {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(dtype, data)));
    node(&mut p, "array").op = Op::Reshape {
        shape: vec![data.len().to_string()],
    };
    p
}

fn rotate(shift: i64) -> Op {
    Op::TensorRotate {
        shift: shift.to_string(),
    }
}

#[test]
fn example_reopens_with_independent_outputs_and_actual_unique_length() {
    let p = sample();
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["sorted"], tensor(Kind::U8, &["1", "1", "2", "3"]));
    assert_eq!(out["descending"], tensor(Kind::U8, &["3", "2", "1", "1"]));
    assert_eq!(out["rotated"], tensor(Kind::U8, &["1", "3", "1", "2"]));
    assert_eq!(out["distinct"], tensor(Kind::U8, &["3", "1", "2"]));
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
    let p = input(Kind::U8, &["3", "1", "3", "2", "1"]);
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["distinct"],
        tensor(Kind::U8, &["3", "1", "2"])
    );
}

#[test]
fn both_sort_directions_are_stable_and_unique_retains_the_first_zero() {
    for (a, b) in [("+0.0", "-0.0"), ("-0.0", "+0.0")] {
        let p = input(Kind::F64, &["1", a, b]);
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["sorted"], tensor(Kind::F64, &[a, b, "1"]));
        assert_eq!(out["descending"], tensor(Kind::F64, &["1", a, b]));
        assert_eq!(out["distinct"], tensor(Kind::F64, &["1", a]));
    }
    let p = input(Kind::I16, &["01", "-2", "1", "+1", "-02"]);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(
        out["sorted"],
        tensor(Kind::I16, &["-2", "-02", "01", "1", "+1"])
    );
    assert_eq!(
        out["descending"],
        tensor(Kind::I16, &["01", "1", "+1", "-2", "-02"])
    );
    assert_eq!(out["distinct"], tensor(Kind::I16, &["01", "-2"]));
}

#[test]
fn equality_is_evaluated_at_the_declared_precision() {
    let p = input(Kind::F32, &["16777217", "16777216", "0"]);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(
        out["sorted"],
        tensor(Kind::F32, &["0", "16777217", "16777216"])
    );
    assert_eq!(out["distinct"], tensor(Kind::F32, &["16777217", "0"]));
    let (a, b, max) = (
        "9007199254740992",
        "9007199254740993",
        "18446744073709551615",
    );
    let p = input(Kind::U64, &[b, a, max, b]);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["sorted"], tensor(Kind::U64, &[a, b, b, max]));
    assert_eq!(out["distinct"], tensor(Kind::U64, &[b, a, max]));
}

#[test]
fn signed_shifts_wrap_without_rounding_or_negating_i64_min() {
    let mut p = input(Kind::U8, &["1", "2", "3"]);
    for (shift, order) in [
        (4, ["3", "1", "2"]),
        (-1, ["2", "3", "1"]),
        (i64::MIN, ["3", "1", "2"]),
        (i64::MAX, ["3", "1", "2"]),
        (9_007_199_254_740_993, ["1", "2", "3"]),
    ] {
        node(&mut p, "rotate").op = rotate(shift);
        let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
        assert_eq!(
            run_project(&reopened, 1).unwrap().outputs["rotated"],
            tensor(Kind::U8, &order)
        );
    }
}

#[test]
fn empty_and_singleton_inputs_need_no_reordering() {
    for data in [&[][..], &["-2"]] {
        let mut p = input(Kind::I64, data);
        node(&mut p, "rotate").op = rotate(i64::MIN);
        let outputs = run_project(&p, 4).unwrap().outputs;
        for id in ["sorted", "descending", "rotated", "distinct"] {
            assert_eq!(outputs[id], tensor(Kind::I64, data));
        }
    }
}

#[test]
fn operations_require_rank_one_one_input_and_version_two() {
    for id in ["sort", "rotate", "unique"] {
        let mut p = sample();
        p.graph
            .nodes
            .retain(|n| n.id == "source" || n.id == "array" || n.id == id);
        node(&mut p, "array").op = Op::Reshape {
            shape: vec!["2".into(), "2".into()],
        };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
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
    for shift in ["1.5", "-9223372036854775809", "9223372036854775808"] {
        let mut p = sample();
        node(&mut p, "rotate").op = Op::TensorRotate {
            shift: shift.into(),
        };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("INDEX", "rotate")
        );
    }
    assert!(Project::read(EXAMPLE.replace("ascending", "unspecified").as_bytes()).is_err());
}

#[test]
fn scratch_space_is_reserved_before_sort_and_unique_start() {
    // One input and one equally sized output fit. Less than one sort
    // entry per element remains in the shared 64 MiB execution budget.
    let width = size_of::<String>() + f64::MAX.to_string().len();
    let length = 64 * 1024 * 1024 / (2 * width + 8);
    let mut p = sample();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "source" | "array" | "rotate"));
    node(&mut p, "source").op = Op::Constant(Value::Number(f64::MAX));
    node(&mut p, "array").op = Op::TensorFill {
        shape: vec![length.to_string()],
    };
    let r = run_project(&p, 1).unwrap();
    assert!(r.trace.iter().any(|m| m.id == "rotate"));
    for op in [
        Op::TensorSort {
            order: SortOrder::Ascending,
        },
        Op::TensorUnique,
    ] {
        node(&mut p, "rotate").op = op;
        let mut started = false;
        let err = debug_project(&p, &mut |event| {
            started |= event.node.id == "rotate";
            Ok(())
        })
        .unwrap_err();
        assert_eq!(err, Diagnostic::new("LIMIT", "rotate"));
        assert!(!started);
    }
}

#[test]
fn nonfinite_input_is_rejected_at_the_first_invalid_position() {
    let p = input(Kind::F64, &["0", "-1", "NaN", "NaN"]);
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("NON_FINITE", "source index=2")
    );
}

#[test]
fn negative_values_and_extreme_keys_preserve_numeric_order() {
    let out = run_project(&input(Kind::F64, &["-1", "-3", "-0", "+0", "2"]), 4)
        .unwrap()
        .outputs;
    assert_eq!(
        out["sorted"],
        tensor(Kind::F64, &["-3", "-1", "-0", "+0", "2"])
    );
    assert_eq!(
        out["descending"],
        tensor(Kind::F64, &["2", "-0", "+0", "-1", "-3"])
    );
    let max = "18446744073709551615";
    let wide = run_project(&input(Kind::U64, &[max, "0", max]), 1)
        .unwrap()
        .outputs;
    assert_eq!(wide["distinct"], tensor(Kind::U64, &[max, "0"]));
    let min = "-9223372036854775808";
    let high = "9223372036854775807";
    let signed = run_project(&input(Kind::I64, &[high, min, "-1"]), 1)
        .unwrap()
        .outputs;
    assert_eq!(signed["sorted"], tensor(Kind::I64, &[min, "-1", high]));
}
