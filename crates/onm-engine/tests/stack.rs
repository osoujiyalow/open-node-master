//! ARR-004. Stack adds a leading axis. Padding is explicit and position-aware.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project, Scalar, Tensor, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/stack.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn decimal(values: &[u64]) -> Vec<String> {
    values.iter().map(u64::to_string).collect()
}

fn data(values: &[u64]) -> Vector {
    Vector {
        dtype: Kind::U8,
        values: decimal(values),
    }
}

fn tensor(shape: &[u64], values: &[u64]) -> Value {
    Value::Tensor(Tensor {
        shape: decimal(shape),
        data: data(values),
    })
}

fn validity(shape: &[u64], values: &[bool]) -> Value {
    Value::BoolTensor {
        shape: decimal(shape),
        values: values.to_vec(),
    }
}

fn padded(shape_a: &[u64], a: &[u64], shape_b: &[u64], b: &[u64]) -> Project {
    let mut p = sample();
    p.graph.nodes.retain(|n| {
        matches!(
            n.id.as_str(),
            "one"
                | "two"
                | "pad"
                | "first"
                | "short"
                | "padded"
                | "filled"
                | "valid_port"
                | "valid"
        )
    });
    for (source, id, shape, values) in [("one", "first", shape_a, a), ("two", "short", shape_b, b)]
    {
        node(&mut p, source).op = Op::Constant(Value::Vector(data(values)));
        let n = node(&mut p, id);
        n.op = Op::Reshape {
            shape: decimal(shape),
        };
        n.inputs = vec![source.into()];
    }
    p
}

#[test]
fn example_stacks_scalars_then_rows_with_or_without_explicit_padding() {
    let p = sample();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["stacked"], tensor(&[2, 2], &[1, 2, 3, 4]));
        assert_eq!(r.outputs["filled"], tensor(&[2, 2], &[1, 2, 3, 0]));
        assert_eq!(
            r.outputs["valid"],
            validity(&[2, 2], &[true, true, true, false])
        );
        assert_eq!(r.trace.iter().filter(|m| m.id == "padded").count(), 1);
    }
}

#[test]
fn strict_shape_mismatch_identifies_the_first_offending_socket() {
    let mut p = sample();
    for (inputs, index) in [
        (vec!["first", "short"], 1),
        (vec!["first", "second", "short", "short"], 2),
    ] {
        node(&mut p, "stack").inputs = inputs.into_iter().map(String::from).collect();
        let expected = Diagnostic::new("SHAPE", &format!("stack input={index}"));
        for jobs in [1, 4] {
            assert_eq!(run_project(&p, jobs).unwrap_err(), expected);
        }
    }
}

#[test]
fn multidimensional_padding_is_per_axis_not_an_append_to_the_flat_buffer() {
    // Deliberately use a real element equal to the pad value.
    let p = padded(&[2, 1], &[0, 2], &[1, 3], &[3, 4, 5]);
    let out = run_project(&p, 4).unwrap().outputs;
    let shape = [2, 2, 3];
    assert_eq!(
        out["filled"],
        tensor(&shape, &[0, 0, 0, 2, 0, 0, 3, 4, 5, 0, 0, 0])
    );
    assert_eq!(
        out["valid"],
        validity(
            &shape,
            &[
                true, false, false, true, false, false, true, true, true, false, false, false,
            ]
        )
    );
}

#[test]
fn empty_axes_can_produce_an_all_padding_result_or_an_empty_result() {
    let mut p = padded(&[2, 0], &[], &[0, 3], &[]);
    node(&mut p, "pad").op = Op::Constant(Value::Typed(Scalar {
        dtype: Kind::U8,
        value: "9".into(),
    }));
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["filled"], tensor(&[2, 2, 3], &[9; 12]));
    assert_eq!(out["valid"], validity(&[2, 2, 3], &[false; 12]));
    let p = padded(&[u64::MAX, 0], &[], &[u64::MAX, 0], &[]);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["filled"], tensor(&[2, u64::MAX, 0], &[]));
    assert_eq!(out["valid"], validity(&[2, u64::MAX, 0], &[]));
}

#[test]
fn a_single_tensor_still_gains_an_axis_and_repeated_inputs_remain_in_order() {
    let mut p = sample();
    node(&mut p, "stack").inputs = vec!["first".into()];
    node(&mut p, "padded").inputs = vec!["pad".into(), "first".into()];
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["stacked"], tensor(&[1, 2], &[1, 2]));
    assert_eq!(out["filled"], out["stacked"]);
    assert_eq!(out["valid"], validity(&[1, 2], &[true, true]));
    node(&mut p, "stack").inputs = vec!["second".into(), "first".into(), "second".into()];
    assert_eq!(
        run_project(&p, 4).unwrap().outputs["stacked"],
        tensor(&[3, 2], &[3, 4, 1, 2, 3, 4])
    );
}

#[test]
fn numeric_scalars_are_not_implicitly_promoted_or_flattened() {
    let mut p = sample();
    node(&mut p, "two").op = Op::Constant(Value::Typed(Scalar {
        dtype: Kind::U16,
        value: "2".into(),
    }));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "first input=1")
    );
    for (id, inputs, index) in [
        ("stack", vec!["first", "two"], 1),
        ("padded", vec!["first", "short"], 0),
        ("padded", vec!["pad", "one"], 1),
        ("padded", vec!["pad", "first", "stack"], 2),
    ] {
        let mut p = sample();
        node(&mut p, id).inputs = inputs.into_iter().map(String::from).collect();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", &format!("{id} input={index}"))
        );
    }
    let mut p = sample();
    node(&mut p, "pad").op = Op::Constant(Value::Number(0.));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "padded input=1")
    );
    node(&mut p, "pad").op = Op::Constant(Value::Bool(false));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "padded input=0")
    );
}

#[test]
fn only_padded_stack_exposes_valid_and_each_variant_requires_inputs_and_v2() {
    for (source, id) in [("stack", "valid"), ("padded", "indices")] {
        let mut p = sample();
        let port = node(&mut p, "valid_port");
        port.inputs = vec![source.into()];
        port.op = Op::Port { id: id.into() };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "valid_port")
        );
    }
    for id in ["stack", "padded"] {
        let mut p = sample();
        node(&mut p, id)
            .inputs
            .truncate(usize::from(id == "padded"));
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

fn assert_limit(p: &Project, id: &str) {
    let mut started = false;
    let err = debug_project(p, &mut |e| {
        started |= e.node.id == id;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("LIMIT", id));
    assert!(!started);
}

#[test]
fn independent_axis_maxima_cannot_expand_tiny_inputs_past_the_element_limit() {
    assert_limit(&padded(&[0, 1000], &[], &[1000, 0], &[]), "padded");
    let overflow = padded(&[0, u64::MAX], &[], &[u64::MAX, 0], &[]);
    assert_eq!(
        run_project(&overflow, 1).unwrap_err(),
        Diagnostic::new("SHAPE", "padded")
    );
}

#[test]
fn repeated_rows_are_reserved_separately_before_dispatch() {
    let mut p = sample();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "one" | "first" | "stack"));
    node(&mut p, "one").op = Op::Constant(Value::Number(f64::MAX));
    let first = node(&mut p, "first");
    first.op = Op::TensorFill {
        shape: decimal(&[70_000]),
    };
    first.inputs = vec!["one".into()];
    node(&mut p, "stack").inputs = vec!["first".into(), "first".into()];
    assert_limit(&p, "stack");
}

#[test]
fn stacking_does_not_convert_u64_inputs_through_f64() {
    let mut p = sample();
    let wide = [u64::MAX, 9_007_199_254_740_993, 3, 4];
    for (id, n) in ["one", "two", "three", "four", "pad"]
        .into_iter()
        .zip(wide.into_iter().chain([0]))
    {
        node(&mut p, id).op = Op::Constant(Value::Typed(Scalar {
            dtype: Kind::U64,
            value: n.to_string(),
        }));
    }
    let out = run_project(&p, 4).unwrap().outputs;
    for (id, values) in [("stacked", wide), ("filled", [wide[0], wide[1], 3, 0])] {
        let Value::Tensor(t) = &out[id] else { panic!() };
        assert_eq!(t.data.dtype, Kind::U64);
        assert_eq!(t.data.values, decimal(&values));
    }
}
