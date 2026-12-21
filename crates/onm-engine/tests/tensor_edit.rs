//! ARR-001, ARR-006, ARR-014. Edits produce new tensors and preserve their inputs.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project, Scalar, Tensor, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/tensor_edit.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn decimal(values: &[u64]) -> Vec<String> {
    values.iter().map(u64::to_string).collect()
}

fn tensor(shape: &[u64], values: &[u64]) -> Value {
    Value::Tensor(Tensor {
        shape: decimal(shape),
        data: Vector {
            dtype: Kind::U8,
            values: decimal(values),
        },
    })
}

fn fill(shape: &[u64]) -> Op {
    Op::TensorFill {
        shape: decimal(shape),
    }
}

fn reverse(axis: i64) -> Op {
    Op::TensorReverse {
        axis: axis.to_string(),
    }
}

fn replace(indices: &[i64]) -> Op {
    Op::TensorReplace {
        indices: indices.iter().map(i64::to_string).collect(),
    }
}

#[test]
fn one_matrix_supplies_independent_edits_after_reopen() {
    let p = sample();
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["filled"], tensor(&[2, 3], &[7; 6]));
    assert_eq!(out["original"], tensor(&[2, 2], &[1, 2, 3, 4]));
    assert_eq!(out["replaced"], tensor(&[2, 2], &[1, 2, 9, 4]));
    assert_eq!(out["rows"], tensor(&[2, 2], &[3, 4, 1, 2]));
    assert_eq!(out["columns"], tensor(&[2, 2], &[2, 1, 4, 3]));
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
}

#[test]
fn edits_preserve_wide_values_and_signed_zero() {
    let mut p = sample();
    node(&mut p, "seed").op = Op::Constant(Value::Number(-0.));
    node(&mut p, "source").op = Op::Constant(Value::Vector(Vector {
        dtype: Kind::U64,
        values: decimal(&[u64::MAX, 2, 3, 4]),
    }));
    let wide = "9007199254740993";
    node(&mut p, "new_value").op = Op::Constant(Value::Typed(Scalar {
        dtype: Kind::U64,
        value: wide.into(),
    }));
    let r = run_project(&p, 1).unwrap();
    let Value::Tensor(filled) = &r.outputs["filled"] else {
        panic!()
    };
    assert_eq!(filled.data.dtype, Kind::F64);
    assert_eq!(filled.data.values, ["-0"; 6]);
    let Value::Tensor(replaced) = &r.outputs["replaced"] else {
        panic!()
    };
    assert_eq!(replaced.data.dtype, Kind::U64);
    assert_eq!(
        replaced.data.values,
        ["18446744073709551615", "2", wide, "4"]
    );
}

#[test]
fn only_the_selected_axis_reverses_even_with_trailing_dimensions() {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(Vector {
        dtype: Kind::U8,
        values: decimal(&[1, 2, 3, 4, 5, 6, 7, 8]),
    }));
    let shape = [2, 2, 1, 2];
    node(&mut p, "matrix").op = Op::Reshape {
        shape: decimal(&shape),
    };
    node(&mut p, "replace").op = replace(&[1, 0, 0, 1]);
    node(&mut p, "reverse_rows").op = reverse(2);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["rows"], out["original"]);
    assert_eq!(out["columns"], tensor(&shape, &[3, 4, 1, 2, 7, 8, 5, 6]));
    assert_eq!(out["replaced"], tensor(&shape, &[1, 2, 3, 4, 5, 9, 7, 8]));
}

#[test]
fn empty_axes_remain_empty_and_cannot_be_written() {
    for shape in [[2, 0], [u64::MAX, 0], [0, u64::MAX]] {
        let mut p = sample();
        node(&mut p, "fill").op = fill(&shape);
        for id in ["reverse_rows", "reverse_columns"] {
            node(&mut p, id).inputs[0] = "fill".into();
        }
        let out = run_project(&p, 1).unwrap().outputs;
        for id in ["filled", "rows", "columns"] {
            assert_eq!(out[id], tensor(&shape, &[]));
        }
        node(&mut p, "replace").inputs[0] = "fill".into();
        let axis = usize::from(shape[0] != 0);
        assert_eq!(
            run_project(&p, 1).unwrap_err(),
            Diagnostic::new("INDEX", &format!("replace axis={axis}"))
        );
    }
}

#[test]
fn element_and_byte_limits_reject_fill_before_evaluation() {
    // The last case fits the element limit. Its f64 decimal representation
    // alone exceeds the execution budget of 64 MiB when repeated 300k times.
    for (length, value) in [(1_000_001, 7.), (u64::MAX, 7.), (300_000, f64::MAX)] {
        let mut p = sample();
        node(&mut p, "seed").op = Op::Constant(Value::Number(value));
        node(&mut p, "fill").op = fill(&[length]);
        let mut started = false;
        let err = debug_project(&p, &mut |event| {
            started |= event.node.id == "fill";
            Ok(())
        })
        .unwrap_err();
        assert_eq!(err, Diagnostic::new("LIMIT", "fill"));
        assert!(!started);
    }
}

#[test]
fn bad_coordinates_and_axes_identify_the_failure() {
    for (indices, axis) in [
        ([1, 2], 1),
        ([-1, 0], 0),
        ([0, i64::MIN], 1),
        ([i64::MAX, 0], 0),
    ] {
        let mut p = sample();
        node(&mut p, "replace").op = replace(&indices);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", &format!("replace axis={axis}"))
        );
    }
    for axis in [-1, 2, i64::MIN, i64::MAX] {
        let mut p = sample();
        node(&mut p, "reverse_rows").op = reverse(axis);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", &format!("reverse_rows axis={axis}"))
        );
    }
}

#[test]
fn invalid_shapes_and_mixed_types_are_blocked_by_validation() {
    for (id, op, code) in [
        ("fill", fill(&[]), "SHAPE"),
        ("fill", fill(&[u64::MAX, 2]), "SHAPE"),
        ("replace", replace(&[1]), "SHAPE"),
        (
            "reverse_rows",
            Op::TensorReverse { axis: "1.5".into() },
            "INDEX",
        ),
    ] {
        let mut p = sample();
        node(&mut p, id).op = op;
        assert_eq!(validate_project(&p).unwrap_err(), Diagnostic::new(code, id));
    }
    let mut p = sample();
    node(&mut p, "new_value").op = Op::Constant(Value::Number(9.));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "replace")
    );
}

#[test]
fn each_operation_requires_its_inputs_and_v2() {
    for op in [fill(&[1]), replace(&[0]), reverse(0)] {
        let mut p = sample();
        p.graph.nodes.retain(|n| n.id == "fill");
        node(&mut p, "fill").inputs.clear();
        node(&mut p, "fill").op = op;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", "fill")
        );
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "fill")
        );
    }
}

fn assert_limit_before_fill(project: &Project, path: &str) {
    let expected = Diagnostic::new("LIMIT", path);
    for jobs in [1, 4] {
        assert_eq!(run_project(project, jobs).unwrap_err(), expected);
    }
    let mut started = Vec::new();
    let err = debug_project(project, &mut |event| {
        if matches!(event.node.op, Op::TensorFill { .. }) {
            started.push(event.path.to_string());
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, expected);
    assert!(started.is_empty(), "{started:?}");
}

#[test]
fn parallel_fills_reserve_the_entire_level_before_either_starts() {
    // Both outputs fit individually. Together the decimal payloads alone
    // exceed 64 MiB. No display nodes charge the budget a second time.
    let mut p = sample();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "seed" | "fill"));
    node(&mut p, "seed").op = Op::Constant(Value::Number(f64::MAX));
    let first = node(&mut p, "fill");
    first.id = "first".into();
    first.op = fill(&[120_000]);
    let mut second = first.clone();
    second.id = "second".into();
    let single = run_project(&p, 1).unwrap();
    assert!(single.trace.iter().any(|m| m.id == "first"));
    p.graph.nodes.push(second);
    assert_limit_before_fill(&p, "second");
}

#[test]
fn nested_fill_limit_reports_the_call_site_and_version() {
    let p = Project::read(
        br#"{
        "schema_version":2,
        "graph":{"nodes":[
            {"id":"run","op":{"call":{"id":"maker","version":1}}}
        ]},
        "subgraphs":[{"id":"maker","version":1,"output":"fill","graph":{"nodes":[
            {"id":"seed","op":{"constant":7}},
            {"id":"fill","op":{"tensor_fill":{"shape":["1000001"]}},"inputs":["seed"]}
        ]}}],
        "layout":{}
    }"#,
    )
    .unwrap();
    assert_limit_before_fill(&p, "run/maker@1/fill");
}
