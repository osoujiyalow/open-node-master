//! ARR-002, ARR-009, ARR-010 — axis metadata, transpose and strict reshape.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project, Scalar, Tensor, Value, Vector, validate_project,
};
use onm_engine::run_project;

fn example() -> Project {
    Project::read(include_bytes!("../../../examples/matrix.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn decimal(values: &[u64]) -> Vec<String> {
    values.iter().map(u64::to_string).collect()
}

fn vector(dtype: Kind, values: &[u64]) -> Vector {
    Vector {
        dtype,
        values: decimal(values),
    }
}

fn tensor(dtype: Kind, shape: &[u64], values: &[u64]) -> Value {
    Value::Tensor(Tensor {
        shape: decimal(shape),
        data: vector(dtype, values),
    })
}

fn reshape(shape: &[u64]) -> Op {
    Op::Reshape {
        shape: decimal(shape),
    }
}

fn count(n: u64) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::U64,
        value: n.to_string(),
    })
}

#[test]
fn matrix_example_distinguishes_transposition_from_reshaping() {
    let p = example();
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["shape"], Value::Vector(vector(Kind::U64, &[2, 3])));
    assert_eq!(out["count"], count(6));
    assert_eq!(
        out["transposed"],
        tensor(Kind::U8, &[3, 2], &[1, 4, 2, 5, 3, 6])
    );
    assert_eq!(
        out["reshaped"],
        tensor(Kind::U8, &[3, 2], &[1, 2, 3, 4, 5, 6])
    );
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
}

#[test]
fn empty_axes_swap_without_allocating_by_axis_length() {
    for (rows, cols) in [(0, 4), (0, 3), (0, 0), (0, u64::MAX), (u64::MAX, 0)] {
        let mut p = example();
        node(&mut p, "source").op = Op::Constant(Value::Vector(vector(Kind::U8, &[])));
        node(&mut p, "matrix").op = reshape(&[rows, cols]);
        node(&mut p, "reshape").op = reshape(&[u64::MAX, u64::MAX, 0]);
        let out = run_project(&p, 4).unwrap().outputs;
        assert_eq!(
            out["shape"],
            Value::Vector(vector(Kind::U64, &[rows, cols]))
        );
        assert_eq!(out["count"], count(0));
        assert_eq!(out["transposed"], tensor(Kind::U8, &[cols, rows], &[]));
        assert_eq!(
            out["reshaped"],
            tensor(Kind::U8, &[u64::MAX, u64::MAX, 0], &[])
        );
    }
}

#[test]
fn two_transposes_preserve_wide_integers_and_reshape_preserves_current_order() {
    let mut p = example();
    let values = [u64::MAX, 0, 1, 2, 3, 4];
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(Kind::U64, &values)));
    node(&mut p, "reshape").inputs = vec!["swap".into()];
    node(&mut p, "reshape").op = Op::Transpose;
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["reshaped"], tensor(Kind::U64, &[2, 3], &values));
    node(&mut p, "reshape").op = reshape(&[1, 2, 3]);
    node(&mut p, "shape_op").inputs = vec!["reshape".into()];
    node(&mut p, "count_op").inputs = vec!["reshape".into()];
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(
        out["reshaped"],
        tensor(Kind::U64, &[1, 2, 3], &[u64::MAX, 2, 0, 3, 1, 4])
    );
    assert_eq!(out["shape"], Value::Vector(vector(Kind::U64, &[1, 2, 3])));
    assert_eq!(out["count"], count(6));
}

#[test]
fn transpose_rejects_non_matrix_ranks_before_execution() {
    for shape in [&[6][..], &[1, 2, 3]] {
        let mut p = example();
        node(&mut p, "matrix").op = reshape(shape);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "swap")
        );
    }
}

#[test]
fn reshape_never_pads_truncates_or_wraps_a_shape_product() {
    let mut p = example();
    node(&mut p, "reshape").op = reshape(&[2, 2]);
    assert_eq!(
        run_project(&p, 1).unwrap_err(),
        Diagnostic::new("SHAPE", "reshape")
    );
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(Kind::U8, &[1, 2, 3, 4])));
    node(&mut p, "matrix").op = reshape(&[2, 2]);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["reshaped"], tensor(Kind::U8, &[2, 2], &[1, 2, 3, 4]));
    for id in ["reshape", "matrix"] {
        node(&mut p, "reshape").op = reshape(&[2, 2]);
        for shape in [[2, 3], [1, 3], [0, 4], [u64::MAX, 2]] {
            node(&mut p, id).op = reshape(&shape);
            assert_eq!(
                run_project(&p, 1).unwrap_err(),
                Diagnostic::new("SHAPE", id)
            );
        }
    }
}

#[test]
fn tensor_operations_require_one_typed_input_and_version_two() {
    for op in [Op::TensorShape, Op::TensorCount, Op::Transpose] {
        let mut p = example();
        p.graph
            .nodes
            .retain(|n| matches!(n.id.as_str(), "source" | "matrix"));
        node(&mut p, "source").op = Op::Constant(Value::Number(1.));
        node(&mut p, "matrix").op = op;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "matrix")
        );
        node(&mut p, "matrix").inputs.clear();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", "matrix")
        );
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "matrix")
        );
    }
}
