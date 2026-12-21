//! TYP-013. Positions count from the right, independent of the machine word size.
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Subgraph, Type, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/bit_set.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn project(width: u32, positions: &[u32]) -> Project {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(Vector {
        dtype: Kind::U32,
        values: positions.iter().map(u32::to_string).collect(),
    }));
    node(&mut p, "positions").op = Op::Reshape {
        shape: vec![positions.len().to_string()],
    };
    node(&mut p, "set").op = Op::BitSet { width };
    p
}

fn bits(width: u32, text: &str) -> Value {
    Value::BitSet {
        width,
        bits: text.into(),
    }
}

#[test]
fn example_deduplicates_positions_and_retains_leading_zero_after_save() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        let out = run_project(&p, jobs).unwrap().outputs;
        assert_eq!(out["out"], bits(4, "0101"));
        assert_eq!(out["out"].ty(), Type::BitSet { width: 4 });
    }
}

#[test]
fn empty_singleton_and_large_sets_keep_the_declared_width() {
    for (width, positions, expected) in [
        (1, &[][..], "0"),
        (1, &[0, 0], "1"),
        (5, &[], "00000"),
        (5, &[4, 1, 4], "10010"),
    ] {
        assert_eq!(
            run_project(&project(width, positions), 1).unwrap().outputs["out"],
            bits(width, expected)
        );
    }
    let result = run_project(&project(1_000_000, &[0, 999_999, 0]), 1).unwrap();
    let Value::BitSet { width, bits } = &result.outputs["out"] else {
        panic!()
    };
    assert_eq!(*width, 1_000_000);
    assert_eq!(bits.len(), 1_000_000);
    assert!(bits.starts_with('1') && bits.ends_with('1'));
    assert!(bits.as_bytes()[1..999_999].iter().all(|b| *b == b'0'));
}

#[test]
fn invalid_width_fails_validation_and_out_of_range_positions_never_wrap() {
    for (width, code) in [(0, "BIT_WIDTH"), (1_000_001, "LIMIT"), (u32::MAX, "LIMIT")] {
        assert_eq!(
            validate_project(&project(width, &[])).unwrap_err(),
            Diagnostic::new(code, "set")
        );
    }
    for positions in [&[4][..], &[0, 3, 4], &[u32::MAX]] {
        assert_eq!(
            run_project(&project(4, positions), 4).unwrap_err(),
            Diagnostic::new("BIT_RANGE", "set")
        );
    }
}

#[test]
fn select_requires_identical_widths_and_preserves_the_selected_bits() {
    let mut p = sample();
    let mut alternate = project(4, &[3, 0]);
    alternate.graph.nodes.retain(|n| n.id != "out");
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
        inputs: vec!["flag".into(), "set".into(), "set_b".into()],
        after: vec![],
    });
    node(&mut p, "out").inputs = vec!["choose".into()];
    for (flag, expected) in [(false, "1001"), (true, "0101")] {
        node(&mut p, "flag").op = Op::Constant(Value::Bool(flag));
        assert_eq!(
            run_project(&p, 4).unwrap().outputs["out"],
            bits(4, expected)
        );
    }
    node(&mut p, "set_b").op = Op::BitSet { width: 5 };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "choose")
    );
}

#[test]
fn only_one_rank_one_u32_tensor_is_accepted_in_version_two() {
    for dtype in [Kind::I32, Kind::U64, Kind::F32] {
        let mut p = sample();
        let Op::Constant(Value::Vector(v)) = &mut node(&mut p, "source").op else {
            panic!()
        };
        v.dtype = dtype;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "set")
        );
    }
    let mut p = sample();
    node(&mut p, "positions").op = Op::Reshape {
        shape: vec!["1".into(), "3".into()],
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "set")
    );
    for (inputs, code) in [
        (vec!["source".into()], "TYPE"),
        (vec![], "ARITY"),
        (vec!["positions".into(), "positions".into()], "ARITY"),
    ] {
        node(&mut p, "set").inputs = inputs;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new(code, "set")
        );
    }
    p.graph.nodes.retain(|n| n.id == "set");
    p.schema_version = 1;
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("VERSION", "set")
    );
}

#[test]
fn width_is_required_and_runtime_values_cannot_be_injected() {
    for bad in [
        "{}",
        r#"{"width":"4"}"#,
        r#"{"width":-1}"#,
        r#"{"width":4294967296}"#,
        r#"{"width":2.5}"#,
    ] {
        let text = EXAMPLE.replace(r#"{"width":4}"#, bad);
        assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    }
    let text = EXAMPLE.replace(
        r#"{"dtype":"u32","values":["0","2","2"]}"#,
        r#"{"width":4,"bits":"0101"}"#,
    );
    assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    assert_eq!(bits(4, "0101").check_typed(), Ok(()));
    assert_eq!(bits(4, "101").check_typed(), Err("BIT_WIDTH"));
    assert_eq!(bits(4, "01x1").check_typed(), Err("BIT_RANGE"));
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(bits(4, "0101"));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "source")
    );
    let mut p = sample();
    let mut param = node(&mut p, "source").clone();
    param.op = Op::Param {
        index: 0,
        ty: Type::BitSet { width: 4 },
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
fn same_level_sets_share_the_byte_budget_before_dispatch() {
    let mut p = project(1_000_000, &[]);
    let template = node(&mut p, "set").clone();
    p.graph.nodes.retain(|n| n.id != "set" && n.id != "out");
    // 67 million bytes fit in 64 MiB, but the 68th parallel output would exceed it.
    for i in 0..68 {
        let mut n = template.clone();
        n.id = format!("bits{i:02}");
        p.graph.nodes.push(n);
    }
    let mut started = false;
    let err = debug_project(&p, &mut |e| {
        if e.node.id.starts_with("bits") {
            started = true;
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("LIMIT", "bits67"));
    assert!(!started);
}
