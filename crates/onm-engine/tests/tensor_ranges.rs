//! ARR-005, ARR-007, ARR-013 — strict ranges and immutable source arrays.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Tensor, Value, Vector, validate_project};
use onm_engine::{debug_project, run_project};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/tensor_ranges.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn decimals(ns: &[u64]) -> Vec<String> {
    ns.iter().map(u64::to_string).collect()
}

fn vector(ns: &[u64]) -> Vector {
    Vector {
        dtype: Kind::U8,
        values: decimals(ns),
    }
}

fn tensor(shape: &[u64], ns: &[u64]) -> Value {
    Value::Tensor(Tensor {
        shape: decimals(shape),
        data: vector(ns),
    })
}

fn array(p: &mut Project, source: &str, id: &str, shape: &[u64], ns: &[u64]) {
    node(p, source).op = Op::Constant(Value::Vector(vector(ns)));
    node(p, id).op = Op::Reshape {
        shape: decimals(shape),
    };
}

fn slice(starts: &[i64], counts: &[Option<u64>]) -> Op {
    Op::TensorSlice {
        starts: starts.iter().map(i64::to_string).collect(),
        counts: counts.iter().map(|c| c.map(|n| n.to_string())).collect(),
    }
}

fn insert(position: i64) -> Op {
    Op::TensorInsert {
        position: position.to_string(),
    }
}

fn concat(axis: i64) -> Op {
    Op::TensorConcat {
        axis: axis.to_string(),
    }
}

#[test]
fn example_round_trip_keeps_to_end_and_both_source_arrays() {
    let p = sample();
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), reopened.to_v2_bytes().unwrap());
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["sliced"], tensor(&[2, 2], &[2, 3, 5, 6]));
    assert_eq!(out["inserted"], tensor(&[4], &[1, 2, 3, 4]));
    assert_eq!(out["joined"], tensor(&[2, 2], &[1, 3, 2, 4]));
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);

    let mut p = reopened;
    node(&mut p, "slice").op = slice(&[0, 1], &[Some(2), Some(2)]);
    node(&mut p, "insert").op = insert(2);
    node(&mut p, "concat").op = concat(0);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["sliced"], tensor(&[2, 2], &[2, 3, 5, 6]));
    assert_eq!(out["inserted"], tensor(&[4], &[1, 4, 2, 3]));
    assert_eq!(out["joined"], tensor(&[4, 1], &[1, 2, 3, 4]));
}

#[test]
fn slice_enforces_each_axis_even_when_another_axis_is_empty() {
    let mut p = sample();
    for (starts, counts, axis) in [
        ([0, 1], [Some(2), Some(3)], 1),
        ([-1, 0], [None, None], 0),
        ([0, 4], [Some(0), None], 1),
        ([0, 1], [Some(0), Some(u64::MAX)], 1),
    ] {
        node(&mut p, "slice").op = slice(&starts, &counts);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", &format!("slice axis={axis}"))
        );
    }
    array(&mut p, "source", "matrix", &[3], &[1, 2, 3]);
    node(&mut p, "slice").op = slice(&[1], &[Some(3)]);
    assert_eq!(
        run_project(&p, 1).unwrap_err(),
        Diagnostic::new("INDEX", "slice axis=0")
    );
    for (start, count, expected) in [
        (1, None, &[2, 3][..]),
        (1, Some(0), &[]),
        (3, None, &[]),
        (3, Some(0), &[]),
    ] {
        node(&mut p, "slice").op = slice(&[start], &[count]);
        assert_eq!(
            run_project(&p, 1).unwrap().outputs["sliced"],
            tensor(&[expected.len() as u64], expected)
        );
    }
}

#[test]
fn insertion_preserves_original_values_on_success_and_failure() {
    let mut p = sample();
    array(&mut p, "outer", "base", &[2], &[1, 2]);
    array(&mut p, "middle", "extra", &[1], &[3]);
    for id in ["base", "extra"] {
        let mut display = node(&mut p, "inserted").clone();
        display.id = format!("original_{id}");
        display.inputs = vec![id.into()];
        p.graph.nodes.push(display);
    }
    for position in [-1, 3, i64::MAX] {
        node(&mut p, "insert").op = insert(position);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", "insert axis=0")
        );
    }
    node(&mut p, "insert").op = insert(2);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["original_base"], tensor(&[2], &[1, 2]));
    assert_eq!(out["original_extra"], tensor(&[1], &[3]));
    assert_eq!(out["inserted"], tensor(&[3], &[1, 2, 3]));
    array(&mut p, "outer", "base", &[0], &[]);
    node(&mut p, "insert").op = insert(0);
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["inserted"],
        tensor(&[1], &[3])
    );
}

#[test]
fn concat_checks_axis_identity_and_block_order_in_three_dimensions() {
    let mut p = sample();
    for axis in [-1, 2, i64::MAX] {
        node(&mut p, "concat").op = concat(axis);
        assert_eq!(
            run_project(&p, 1).unwrap_err(),
            Diagnostic::new("INDEX", &format!("concat axis={axis}"))
        );
    }
    node(&mut p, "concat").op = concat(1);
    array(&mut p, "second", "right", &[1, 2], &[3, 4]);
    assert_eq!(
        run_project(&p, 1).unwrap_err(),
        Diagnostic::new("SHAPE", "concat axis=0")
    );
    array(&mut p, "first", "left", &[2, 1, 2], &[1, 2, 3, 4]);
    array(
        &mut p,
        "second",
        "right",
        &[2, 2, 2],
        &[5, 6, 7, 8, 9, 10, 11, 12],
    );
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(
        out["joined"],
        tensor(&[2, 3, 2], &[1, 2, 5, 6, 7, 8, 3, 4, 9, 10, 11, 12])
    );
}

#[test]
fn empty_tensors_still_check_axis_addition_overflow() {
    let mut p = sample();
    array(&mut p, "source", "matrix", &[0, u64::MAX], &[]);
    node(&mut p, "slice").op = slice(&[0, 1], &[None, None]);
    array(&mut p, "first", "left", &[0, u64::MAX], &[]);
    array(&mut p, "second", "right", &[0, 0], &[]);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["sliced"], tensor(&[0, u64::MAX - 1], &[]));
    assert_eq!(out["joined"], tensor(&[0, u64::MAX], &[]));
    array(&mut p, "second", "right", &[0, 1], &[]);
    assert_eq!(
        run_project(&p, 1).unwrap_err(),
        Diagnostic::new("SHAPE", "concat axis=1")
    );
}

#[test]
fn shared_operand_is_counted_twice_for_output_limits() {
    // More than one million elements, then a smaller decimal payload whose
    // input plus doubled output exceeds the 64 MiB execution budget.
    for (size, value) in [(500_001, 1.), (70_000, f64::MAX)] {
        let mut p = sample();
        p.graph
            .nodes
            .retain(|n| matches!(n.id.as_str(), "source" | "matrix" | "insert"));
        node(&mut p, "source").op = Op::Constant(Value::Number(value));
        node(&mut p, "matrix").op = Op::TensorFill {
            shape: decimals(&[size]),
        };
        node(&mut p, "insert").inputs = vec!["matrix".into(), "matrix".into()];
        for op in [insert(0), concat(0)] {
            node(&mut p, "insert").op = op;
            let mut started = false;
            let err = debug_project(&p, &mut |e| {
                started |= e.node.id == "insert";
                Ok(())
            })
            .unwrap_err();
            assert_eq!(err, Diagnostic::new("LIMIT", "insert"));
            assert!(!started);
        }
    }
}

#[test]
fn malformed_ranges_and_incompatible_tensor_inputs_fail_validation() {
    let mut p = sample();
    node(&mut p, "slice").op = slice(&[0], &[None, None]);
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("SHAPE", "slice")
    );
    node(&mut p, "slice").op = Op::TensorSlice {
        starts: decimals(&[0, 0]),
        counts: vec![None, Some("-1".into())],
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("SHAPE", "slice axis=1")
    );
    for (id, left, right) in [("insert", "left", "right"), ("concat", "base", "right")] {
        let mut p = sample();
        node(&mut p, id).inputs = vec![left.into(), right.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
    }
    for (id, source) in [("insert", "middle"), ("concat", "second")] {
        let mut p = sample();
        node(&mut p, source).op = Op::Constant(Value::Vector(Vector {
            dtype: Kind::I8,
            values: decimals(&[1, 2]),
        }));
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
    }
}

#[test]
fn range_operations_require_version_two_and_connected_inputs() {
    for id in ["slice", "insert", "concat"] {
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

#[test]
fn concatenation_with_an_empty_side_preserves_unsigned_extremes() {
    for (a, b) in [("first", "second"), ("second", "first")] {
        let mut p = sample();
        let data = [u64::MAX, 0, 1, 2, 3, 4];
        for (source, dims, values) in [(a, [2, 0], &[][..]), (b, [2, 3], &data[..])] {
            let id = if source == "first" { "left" } else { "right" };
            array(&mut p, source, id, &dims, values);
            let Op::Constant(Value::Vector(v)) = &mut node(&mut p, source).op else {
                unreachable!()
            };
            v.dtype = Kind::U64;
        }
        node(&mut p, "slice").inputs = vec!["concat".into()];
        node(&mut p, "slice").op = slice(&[0, 0], &[None, Some(1)]);
        let out = run_project(&p, 4).unwrap().outputs;
        let wide = |shape: &[u64], values: &[u64]| {
            Value::Tensor(Tensor {
                shape: decimals(shape),
                data: Vector {
                    dtype: Kind::U64,
                    values: decimals(values),
                },
            })
        };
        assert_eq!(out["joined"], wide(&[2, 3], &data));
        assert_eq!(out["sliced"], wide(&[2, 1], &[u64::MAX, 2]));
    }
}
