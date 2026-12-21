//! LOG-017 and ARR-020. Selection preserves original positions, including duplicates.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project, Tensor, Type, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/mask.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn mask(shape: &[u64], values: &[bool]) -> Op {
    Op::BoolTensor {
        shape: shape.iter().map(u64::to_string).collect(),
        values: values.to_vec(),
    }
}

fn vector(dtype: Kind, values: &[u64]) -> Vector {
    Vector {
        dtype,
        values: values.iter().map(u64::to_string).collect(),
    }
}

fn tensor(dtype: Kind, values: &[u64]) -> Value {
    Value::Tensor(Tensor {
        shape: vec![values.len().to_string()],
        data: vector(dtype, values),
    })
}

fn all_only() -> Project {
    let mut p = sample();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "mask" | "all" | "all_true"));
    p
}

#[test]
fn example_keeps_duplicate_samples_and_their_original_indices_after_save() {
    let p = sample();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["selected"], tensor(Kind::U8, &[7, 7]));
        assert_eq!(r.outputs["indices"], tensor(Kind::U64, &[0, 2]));
        assert_eq!(r.outputs["all_true"], Value::Bool(false));
        assert_eq!(r.trace.iter().filter(|m| m.id == "filter").count(), 1);
    }
}

#[test]
fn all_reduces_every_axis_and_is_true_for_an_empty_tensor() {
    let mut p = all_only();
    for (shape, values, expected) in [
        (&[2, 2][..], &[true, true, true, false][..], false),
        (&[2], &[true, true], true),
        (&[1, 2, 1], &[false, true], false),
        (&[0], &[], true),
        (&[u64::MAX, 0], &[], true),
    ] {
        node(&mut p, "mask").op = mask(shape, values);
        let mut observed = None;
        let r = debug_project(&p, &mut |event| {
            if event.node.id == "mask" {
                observed = event.output.cloned();
            }
            Ok(())
        })
        .unwrap();
        let value = observed.unwrap();
        assert_eq!(value.ty(), Type::BoolTensor { rank: shape.len() });
        assert_eq!(
            value,
            Value::BoolTensor {
                shape: shape.iter().map(u64::to_string).collect(),
                values: values.to_vec()
            }
        );
        assert_eq!(r.outputs["all_true"], Value::Bool(expected));
    }
}

#[test]
fn empty_and_all_false_masks_return_two_typed_empty_arrays() {
    for n in [0, 3] {
        let mut p = sample();
        node(&mut p, "source").op = Op::Constant(Value::Vector(vector(Kind::I32, &vec![1; n])));
        node(&mut p, "array").op = Op::Reshape {
            shape: vec![n.to_string()],
        };
        node(&mut p, "mask").op = mask(&[n as u64], &vec![false; n]);
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["selected"], tensor(Kind::I32, &[]));
        assert_eq!(out["indices"], tensor(Kind::U64, &[]));
        assert_eq!(out["all_true"], Value::Bool(n == 0));
    }
}

#[test]
fn all_true_retains_u64_precision_and_input_order() {
    let mut p = sample();
    let values = [u64::MAX, 0, 9_007_199_254_740_993];
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(Kind::U64, &values)));
    node(&mut p, "mask").op = mask(&[3], &[true; 3]);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["selected"], tensor(Kind::U64, &values));
    assert_eq!(out["indices"], tensor(Kind::U64, &[0, 1, 2]));
}

#[test]
fn short_and_long_masks_report_both_lengths_without_partial_outputs() {
    for n in [1, 4] {
        let mut p = sample();
        node(&mut p, "mask").op = mask(&[n as u64], &vec![true; n]);
        let mut downstream = false;
        let err = debug_project(&p, &mut |e| {
            downstream |= matches!(e.node.id.as_str(), "selected" | "indices_port" | "indices");
            Ok(())
        })
        .unwrap_err();
        assert!(!downstream);
        assert_eq!(
            err,
            Diagnostic::new("MASK_LENGTH", &format!("filter values=3 mask={n}"))
        );
        assert_eq!(run_project(&p, 4).unwrap_err(), err);
    }
}

#[test]
fn invalid_shapes_and_literal_element_types_are_rejected() {
    for (op, code) in [
        (mask(&[], &[]), "SHAPE"),
        (mask(&[2, 2], &[true]), "SHAPE"),
        (mask(&[u64::MAX, 2], &[]), "SHAPE"),
        (mask(&[1_000_001], &[]), "LIMIT"),
        (
            Op::BoolTensor {
                shape: vec!["0".into()],
                values: vec![false; 1_000_001],
            },
            "LIMIT",
        ),
    ] {
        let mut p = all_only();
        node(&mut p, "mask").op = op;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new(code, "mask")
        );
    }
    let mut p = all_only();
    node(&mut p, "mask").op = Op::BoolTensor {
        shape: vec!["1000000".into()],
        values: vec![true; 1_000_000],
    };
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["all_true"],
        Value::Bool(true)
    );
    for bad in ["[1,0,1]", r#"["true",false,true]"#] {
        let json = EXAMPLE.replace("[true,false,true]", bad);
        assert_eq!(Project::read(json.as_bytes()).unwrap_err().code, "JSON");
    }
}

#[test]
fn numeric_data_is_not_boolean_and_only_direct_mask_outputs_have_indices() {
    for (id, slot, source, code) in [
        ("all", 0, "array", "TYPE"),
        ("filter", 0, "mask", "TYPE"),
        ("filter", 1, "array", "TYPE"),
        ("indices_port", 0, "array", "OUTPUT"),
    ] {
        let mut p = sample();
        node(&mut p, id).inputs[slot] = source.into();
        assert_eq!(validate_project(&p).unwrap_err(), Diagnostic::new(code, id));
    }
    let mut p = sample();
    node(&mut p, "indices_port").op = Op::Port {
        id: "removed".into(),
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("OUTPUT", "indices_port")
    );
    for id in ["mask", "array"] {
        let mut p = sample();
        node(&mut p, id).op = if id == "mask" {
            mask(&[1, 3], &[true; 3])
        } else {
            Op::Reshape {
                shape: vec!["1".into(), "3".into()],
            }
        };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "filter")
        );
    }
}

#[test]
fn v2_operations_check_input_counts_and_reject_legacy_use() {
    for id in ["mask", "all", "filter"] {
        let mut p = sample();
        if id == "mask" {
            node(&mut p, id).inputs.push("source".into());
        } else {
            node(&mut p, id).inputs.pop();
        }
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
fn unwired_indices_count_towards_the_shared_budget_but_rejected_samples_do_not() {
    // Two copies of the numeric data fit with eight spare bytes per item.
    // A selected index needs a String plus decimal digits, even without a port.
    let width = size_of::<String>() + f64::MAX.to_string().len();
    let n = 64 * 1024 * 1024 / (width * 2 + 8);
    let mut p = sample();
    p.graph.nodes.retain(|n| {
        matches!(
            n.id.as_str(),
            "source" | "array" | "mask" | "filter" | "selected"
        )
    });
    node(&mut p, "source").op = Op::Constant(Value::Number(f64::MAX));
    node(&mut p, "array").op = Op::TensorFill {
        shape: vec![n.to_string()],
    };
    node(&mut p, "mask").op = mask(&[n as u64], &vec![false; n]);
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["selected"],
        tensor(Kind::F64, &[])
    );
    node(&mut p, "mask").op = mask(&[n as u64], &vec![true; n]);
    let mut started = false;
    let err = debug_project(&p, &mut |e| {
        started |= e.node.id == "filter";
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("LIMIT", "filter"));
    assert!(!started);
}

#[test]
fn only_the_checked_node_constructs_a_boolean_tensor() {
    let mut p = all_only();
    node(&mut p, "mask").op = Op::Constant(Value::BoolTensor {
        shape: vec!["1".into()],
        values: vec![true],
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "mask")
    );
    node(&mut p, "mask").op = Op::Param {
        index: 0,
        ty: Type::BoolTensor { rank: 1 },
        default: None,
    };
    p.graph.nodes.retain(|n| n.id != "all_true");
    let mut caller = sample();
    caller.subgraphs.push(onm_core::Subgraph {
        id: "check".into(),
        version: 1,
        graph: p.graph,
        output: "all".into(),
        exports: vec![],
        stop: None,
    });
    assert_eq!(
        validate_project(&caller).unwrap_err(),
        Diagnostic::new("TYPE", "mask")
    );
}
