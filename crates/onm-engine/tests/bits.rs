//! LOG-014..016. Shifts, rotations and bit ranges have distinct boundaries.
use onm_core::{
    BitDirection::{Left, Right},
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Value, validate_project,
};
use onm_engine::{debug_project, run_project, run_project_detailed};

const EXAMPLE: &str = include_str!("../../../examples/bits.onm");
const WIDTHS: [(Kind, u64); 4] = [
    (Kind::U8, 8),
    (Kind::U16, 16),
    (Kind::U32, 32),
    (Kind::U64, 64),
];

fn scalar(dtype: Kind, n: u64) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: n.to_string(),
    })
}

fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
    Node {
        id: id.into(),
        op,
        label: String::new(),
        inputs: inputs.iter().map(|s| s.to_string()).collect(),
        after: vec![],
    }
}

fn project(op: Op, args: &[Value]) -> Project {
    let mut nodes = Vec::new();
    let ids = &["x", "p", "n"][..args.len()];
    for (&id, arg) in ids.iter().zip(args) {
        nodes.push(node(id, Op::Constant(arg.clone()), &[]));
    }
    nodes.push(node("bits", op, ids));
    nodes.push(node("out", Op::Display, &["bits"]));
    Project {
        schema_version: 2,
        graph: Graph { nodes },
        subgraphs: vec![],
        layout: Default::default(),
    }
}

fn eval(op: Op, dtype: Kind, x: u64, controls: &[u64]) -> Result<Value, Diagnostic> {
    let mut args = vec![scalar(dtype, x)];
    args.extend(controls.iter().map(|&n| scalar(Kind::U64, n)));
    Ok(run_project(&project(op, &args), 1)?
        .outputs
        .remove("out")
        .unwrap())
}

#[test]
fn reopened_example_preserves_directions_and_right_aligned_field() {
    let p = Project::read(EXAMPLE.as_bytes()).unwrap();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["shifted"], scalar(Kind::U8, 0x02));
    assert_eq!(out["rotated"], scalar(Kind::U8, 0xc0));
    assert_eq!(out["extracted"], scalar(Kind::U8, 5));
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, out);
}

#[test]
fn shifts_discard_bits_while_rotations_wrap() {
    use Kind::U8;
    for (x, k, direction, rotated, shifted) in [
        (0x81, 1, Left, 0x03, Some(0x02)),
        (0x81, 1, Right, 0xc0, Some(0x40)),
        (0x81, 9, Left, 0x03, None),
        (0x81, 8, Right, 0x81, None),
        (0x01, 1, Right, 0x80, Some(0)),
        (0x01, 8, Right, 0x01, None),
    ] {
        assert_eq!(
            eval(Op::BitRotate { direction }, U8, x, &[k]).unwrap(),
            scalar(U8, rotated)
        );
        let expected = shifted
            .map(|n| scalar(U8, n))
            .ok_or_else(|| Diagnostic::new("BIT_RANGE", "bits"));
        assert_eq!(eval(Op::BitShift { direction }, U8, x, &[k]), expected);
    }
}

#[test]
fn width_and_full_u64_distance_are_never_narrowed_before_validation() {
    for (dtype, width) in WIDTHS {
        let high = 1_u64 << (width - 1);
        for direction in [Left, Right] {
            let shift = |k| eval(Op::BitShift { direction }, dtype, high + 1, &[k]);
            let rotate = |k| eval(Op::BitRotate { direction }, dtype, 1, &[k]);
            assert_eq!(shift(0).unwrap(), scalar(dtype, high + 1));
            assert_eq!(
                shift(width - 1).unwrap(),
                scalar(dtype, if direction == Left { high } else { 1 })
            );
            for k in [width, width + 1, 1_u64 << 32, u64::MAX] {
                assert_eq!(shift(k), Err(Diagnostic::new("BIT_RANGE", "bits")));
            }
            for k in [0, width, width * 3, 1_u64 << 32] {
                assert_eq!(rotate(k).unwrap(), scalar(dtype, 1));
            }
            assert_eq!(
                rotate(u64::MAX).unwrap(),
                scalar(dtype, if direction == Left { high } else { 2 })
            );
        }
    }
}

#[test]
fn full_width_and_last_bit_are_valid_but_empty_and_overrunning_ranges_fail() {
    for (dtype, width) in WIDTHS {
        let x = (1_u64 << (width - 1)) | 0x36;
        let get = |p, n| eval(Op::BitExtract, dtype, x, &[p, n]);
        assert_eq!(get(2, 3).unwrap(), scalar(dtype, 5));
        assert_eq!(get(0, width).unwrap(), scalar(dtype, x));
        assert_eq!(get(width - 1, 1).unwrap(), scalar(dtype, 1));
        for (p, n) in [
            (0, 0),
            (0, width + 1),
            (width, 1),
            (width - 1, 2),
            (u64::MAX, 1),
            (1, u64::MAX),
        ] {
            assert_eq!(get(p, n), Err(Diagnostic::new("BIT_RANGE", "bits")));
        }
    }
    assert_eq!(
        eval(Op::BitExtract, Kind::U64, u64::MAX, &[0, 64]).unwrap(),
        scalar(Kind::U64, u64::MAX)
    );
}

#[test]
fn independent_range_failures_stop_before_any_display() {
    let mut p = Project::read(EXAMPLE.as_bytes()).unwrap();
    for (id, n) in [("k", 8), ("p", 7)] {
        p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap().op =
            Op::Constant(scalar(Kind::U64, n));
    }
    let mut display = false;
    let first = debug_project(&p, &mut |e| {
        display |= matches!(e.node.op, Op::Display);
        Ok(())
    })
    .unwrap_err();
    assert!(!display);
    assert_eq!(first, Diagnostic::new("BIT_RANGE", "extract"));
    for jobs in [1, 4] {
        let errors = run_project_detailed(&p, jobs).unwrap_err();
        assert_eq!(errors.primary, first);
        assert_eq!(errors.related, [Diagnostic::new("BIT_RANGE", "shift")]);
    }
}

#[test]
fn controls_are_exact_u64_and_data_must_be_unsigned() {
    let u = scalar(Kind::U64, 1);
    let negative = |dtype| {
        Value::Typed(Scalar {
            dtype,
            value: "-1".into(),
        })
    };
    for op in [
        Op::BitShift { direction: Left },
        Op::BitRotate { direction: Right },
        Op::BitExtract,
    ] {
        let len = if op == Op::BitExtract { 3 } else { 2 };
        for slot in 0..len {
            for bad in [
                Value::Number(1.),
                Value::Bool(true),
                scalar(Kind::F32, 1),
                negative(Kind::I64),
            ] {
                let mut args = vec![u.clone(); len];
                args[slot] = bad;
                assert_eq!(
                    validate_project(&project(op.clone(), &args))
                        .unwrap_err()
                        .code,
                    "TYPE"
                );
            }
            if slot > 0 {
                let mut args = vec![u.clone(); len];
                args[slot] = scalar(Kind::U32, 1);
                assert_eq!(
                    validate_project(&project(op.clone(), &args))
                        .unwrap_err()
                        .code,
                    "TYPE"
                );
                args[slot] = negative(Kind::U64);
                assert_eq!(
                    validate_project(&project(op.clone(), &args))
                        .unwrap_err()
                        .code,
                    "NUM_RANGE"
                );
            }
        }
        let mut p = project(op, &vec![u.clone(); len - 1]);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", "bits")
        );
        p.graph.nodes.retain(|n| n.id == "bits");
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", "bits")
        );
    }
}

#[test]
fn direction_is_required_and_must_be_an_explicit_choice() {
    for valid in [r#"{"direction":"left"}"#, r#"{"direction":"right"}"#] {
        for invalid in [
            "{}",
            r#"{"direction":"up"}"#,
            r#"{"direction":-1}"#,
            r#"{"direction":"left","k":2}"#,
        ] {
            let text = EXAMPLE.replace(valid, invalid);
            assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
        }
    }
}
