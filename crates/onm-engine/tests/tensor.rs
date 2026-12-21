//! Scenario 5 — zero-based array access, correction and inclusive thresholds.
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Tensor, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run, run_project};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/tensor.onm")).unwrap()
}

fn scalar(dtype: Kind, value: &str) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: value.into(),
    })
}

fn index(indices: &[Option<&str>]) -> Op {
    Op::NdIndex {
        indices: indices.iter().map(|i| i.map(String::from)).collect(),
    }
}

#[test]
fn scenario_five_reads_one_unsigned_element_before_signed_correction() {
    let p = Project::read(&sample().to_v2_bytes().unwrap()).unwrap();
    let mut reads = Vec::new();
    let serial = debug_project(&p, &mut |event| {
        if event.path == "adjust/correction@1/read" {
            reads.extend(event.output.cloned());
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(reads, [scalar(Kind::U8, "255")]);
    assert_eq!(serial.outputs["corrected"], scalar(Kind::I16, "254"));
    assert_eq!(serial.outputs["at_low"], Value::Bool(true));
    assert_eq!(serial.outputs["at_high"], Value::Bool(false));
    assert_eq!(run_project(&p, 4).unwrap().outputs, serial.outputs);
}

#[test]
fn invalid_subgraph_index_stops_before_sum_and_both_comparisons() {
    let mut p = sample();
    let read = p.subgraphs[0]
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "read")
        .unwrap();
    read.op = index(&[Some("2"), Some("0")]);
    let mut started = Vec::new();
    let err = debug_project(&p, &mut |event| {
        if event.output.is_none() {
            started.push(event.node.id.clone());
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(
        err,
        Diagnostic::new("INDEX", "adjust/correction@1/read axis=0")
    );
    assert!(started.iter().any(|id| id == "read"));
    assert!(
        !started
            .iter()
            .any(|id| matches!(id.as_str(), "sum" | "check_low" | "check_high"))
    );
    assert_eq!(run_project(&p, 4).unwrap_err(), err);
}

#[test]
fn disconnected_correction_prevents_even_the_array_read() {
    let mut p = sample();
    let adjust = p.graph.nodes.iter_mut().find(|n| n.id == "adjust").unwrap();
    adjust.inputs.pop();
    let mut visits = 0;
    let err = debug_project(&p, &mut |_| {
        visits += 1;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("ARITY", r#"adjust missing=["補正"]"#));
    assert_eq!(visits, 0);
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn vector(data: &[&str]) -> Vector {
    Vector {
        dtype: Kind::U64,
        values: strings(data),
    }
}

fn tensor(shape: &[&str], data: &[&str]) -> Value {
    Value::Tensor(Tensor {
        shape: strings(shape),
        data: vector(data),
    })
}

fn extract(data: &[&str], shape: &[&str], indices: &[Option<&str>]) -> Result<Value, Diagnostic> {
    let node = |id: &str, op, source: Option<&str>| Node {
        id: id.into(),
        label: String::new(),
        op,
        inputs: source.into_iter().map(String::from).collect(),
        after: vec![],
    };
    let graph = Graph {
        nodes: vec![
            node("data", Op::Constant(Value::Vector(vector(data))), None),
            node(
                "matrix",
                Op::Reshape {
                    shape: strings(shape),
                },
                Some("data"),
            ),
            node("item", index(indices), Some("matrix")),
            node("out", Op::Display, Some("item")),
        ],
    };
    Ok(run(&graph, 1)?.outputs.remove("out").unwrap())
}

#[test]
fn last_axis_advances_fastest_and_omitted_axes_keep_their_order() {
    let data = ["0", "1", "2", "3", "4", "5"];
    let at = |indices: &[Option<&str>]| extract(&data, &["2", "3"], indices).unwrap();
    assert_eq!(at(&[Some("1"), Some("0")]), scalar(Kind::U64, "3"));
    assert_eq!(at(&[None, Some("1")]), tensor(&["2"], &["1", "4"]));
    assert_eq!(at(&[Some("0"), None]), tensor(&["3"], &["0", "1", "2"]));
    assert_eq!(at(&[None, None]), tensor(&["2", "3"], &data));
    let wide = "18446744073709551615";
    let cube = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", wide];
    assert_eq!(
        extract(&cube, &["2", "2", "3"], &[None, Some("1"), None]).unwrap(),
        tensor(&["2", "3"], &["3", "4", "5", "9", "10", wide])
    );
}

#[test]
fn zero_is_an_element_but_empty_axes_have_no_default_element() {
    assert_eq!(
        extract(&["0"], &["1"], &[Some("0")]).unwrap(),
        scalar(Kind::U64, "0")
    );
    assert_eq!(
        extract(&[], &["0"], &[Some("0")]),
        Err(Diagnostic::new("INDEX", "item axis=0"))
    );
    assert_eq!(
        extract(&[], &["2", "0"], &[None, None]).unwrap(),
        tensor(&["2", "0"], &[])
    );
    assert_eq!(
        extract(&[], &["2", "0"], &[Some("1"), None]).unwrap(),
        tensor(&["0"], &[])
    );
    assert_eq!(
        extract(&[], &["2", "0"], &[None, Some("0")]),
        Err(Diagnostic::new("INDEX", "item axis=1"))
    );
}

#[test]
fn both_ends_of_signed_index_range_report_the_bad_axis() {
    for i in ["-1", "-9223372036854775808", "2", "9223372036854775807"] {
        assert_eq!(
            extract(&["0", "1"], &["1", "2"], &[None, Some(i)]),
            Err(Diagnostic::new("INDEX", "item axis=1"))
        );
    }
}

#[test]
fn invalid_shapes_indices_and_tensor_port_ranks_are_rejected() {
    for shape in [
        &[][..],
        &["2"],
        &["18446744073709551615", "2"],
        &["18446744073709551616"],
        &["-1"],
        &["1.0"],
    ] {
        let axes = vec![None; shape.len()];
        assert_eq!(extract(&["0"], shape, &axes).unwrap_err().code, "SHAPE");
    }
    assert_eq!(
        extract(&["0"], &["1"], &[None, None]).unwrap_err().code,
        "SHAPE"
    );
    for i in ["1.0", "9223372036854775808", "-9223372036854775809"] {
        assert_eq!(
            extract(&["0"], &["1"], &[Some(i)]).unwrap_err().code,
            "INDEX"
        );
    }
    let mut p = sample();
    let reshape = p
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == "reshape")
        .unwrap();
    reshape.op = Op::Reshape {
        shape: strings(&["4"]),
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "adjust")
    );
}

#[test]
fn zero_last_axis_suppresses_overflow_but_keeps_bounds_checks() {
    let wide = "18446744073709551615";
    let dims = &[wide, "2", "0"];
    assert_eq!(
        extract(&[], dims, &[None, Some("1"), None]).unwrap(),
        tensor(&[wide, "0"], &[])
    );
    assert_eq!(
        extract(&[], dims, &[None, Some("2"), None]),
        Err(Diagnostic::new("INDEX", "item axis=1"))
    );
}
