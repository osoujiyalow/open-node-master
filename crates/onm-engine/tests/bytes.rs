//! TYP-009. Byte sequences do not require text decoding.
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Subgraph, Tensor, Type, Value, Vector,
    validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/bytes.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn data(raw: &[u8]) -> Vector {
    Vector {
        dtype: Kind::U8,
        values: raw.iter().map(u8::to_string).collect(),
    }
}

fn project(raw: &[u8]) -> Project {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(data(raw)));
    node(&mut p, "array").op = Op::Reshape {
        shape: vec![raw.len().to_string()],
    };
    p
}

fn check(p: &Project, jobs: usize, raw: &[u8]) {
    let result = run_project(p, jobs).unwrap();
    assert_eq!(result.outputs["bytes"].ty(), Type::Bytes);
    assert_eq!(
        result.outputs["bytes"],
        Value::Bytes {
            bytes: raw.to_vec()
        }
    );
    assert_eq!(
        result.outputs["restored"],
        Value::Tensor(Tensor {
            shape: vec![raw.len().to_string()],
            data: data(raw)
        })
    );
    assert_eq!(
        result.outputs["length"],
        Value::Typed(Scalar {
            dtype: Kind::U64,
            value: raw.len().to_string()
        })
    );
}

#[test]
fn nul_and_invalid_utf8_survive_round_trip_and_save() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        check(&p, jobs, &[0, 255, 0]);
    }
}

#[test]
fn empty_repeated_and_every_possible_byte_preserve_order() {
    let all: Vec<_> = (0..=u8::MAX).rev().collect();
    for raw in [&[][..], &[0], &[255, 255, 0, 128, 192, 254], &all] {
        check(&project(raw), 1, raw);
    }
}

#[test]
fn same_type_select_preserves_binary_payload() {
    let mut p = sample();
    let mut alternate = project(&[255, 0]);
    alternate
        .graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "source" | "array" | "pack"));
    for mut n in alternate.graph.nodes {
        n.id.push_str("_b");
        for input in &mut n.inputs {
            input.push_str("_b");
        }
        p.graph.nodes.push(n);
    }
    p.graph.nodes.push(Node {
        id: "flag".into(),
        label: String::new(),
        op: Op::Constant(Value::Bool(false)),
        inputs: vec![],
        after: vec![],
    });
    p.graph.nodes.push(Node {
        id: "choose".into(),
        label: String::new(),
        op: Op::Select,
        inputs: vec!["flag".into(), "pack".into(), "pack_b".into()],
        after: vec![],
    });
    for id in ["bytes", "unpack"] {
        node(&mut p, id).inputs = vec!["choose".into()];
    }
    for (flag, expected) in [(false, &[255, 0][..]), (true, &[0, 255, 0][..])] {
        node(&mut p, "flag").op = Op::Constant(Value::Bool(flag));
        check(&p, 4, expected);
    }
}

#[test]
fn only_rank_one_u8_tensors_can_be_packed_and_only_bytes_unpacked() {
    for dtype in [Kind::I8, Kind::U16, Kind::F32] {
        let mut p = project(&[0]);
        let Op::Constant(Value::Vector(v)) = &mut node(&mut p, "source").op else {
            panic!()
        };
        v.dtype = dtype;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "pack")
        );
    }
    let mut p = sample();
    node(&mut p, "array").op = Op::Reshape {
        shape: vec!["1".into(), "3".into()],
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "pack")
    );
    for (id, source) in [
        ("pack", "source"),
        ("unpack", "source"),
        ("unpack", "array"),
    ] {
        let mut p = sample();
        node(&mut p, id).inputs = vec![source.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
    }
}

#[test]
fn both_conversions_are_unary_and_version_two_only() {
    for id in ["pack", "unpack"] {
        let mut p = sample();
        node(&mut p, id).inputs.clear();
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
fn bytes_cannot_be_forged_as_raw_constants_or_parameters() {
    let text = EXAMPLE.replace(
        r#"{"dtype":"u8","values":["0","255","0"]}"#,
        r#"{"bytes":[0,255,0]}"#,
    );
    assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Bytes {
        bytes: vec![0, 255, 0],
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "source")
    );
    let mut p = sample();
    let mut param = node(&mut p, "source").clone();
    param.op = Op::Param {
        index: 0,
        ty: Type::Bytes,
        default: None,
    };
    p.subgraphs.push(Subgraph {
        id: "identity".into(),
        version: 1,
        output: "source".into(),
        exports: vec![],
        stop: None,
        graph: Graph { nodes: vec![param] },
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "source")
    );
}

#[test]
fn parallel_unpack_reserves_expanded_decimal_storage_before_dispatch() {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Typed(Scalar {
        dtype: Kind::U8,
        value: "255".into(),
    }));
    node(&mut p, "array").op = Op::TensorFill {
        shape: vec!["100000".into()],
    };
    let template = node(&mut p, "unpack").clone();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "source" | "array" | "pack"));
    // 4.8 million raw bytes fit in 64 MiB. Their decimal strings and headers
    // exceed that limit even on a 32-bit host.
    for i in 0..48 {
        let mut n = template.clone();
        n.id = format!("unpack{i:02}");
        p.graph.nodes.push(n);
    }
    let mut started = false;
    let err = debug_project(&p, &mut |event| {
        if event.node.id.starts_with("unpack") {
            started = true;
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err.code, "LIMIT");
    assert!(err.node.starts_with("unpack"));
    assert!(!started);
}
