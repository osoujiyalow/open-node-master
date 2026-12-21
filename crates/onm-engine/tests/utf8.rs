//! Scenario 6 — scalar offsets never stand for byte offsets.
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/utf8.onm")).unwrap()
}

fn bytes(raw: &[u8]) -> Value {
    Value::Vector(Vector {
        dtype: Kind::U8,
        values: raw.iter().map(u8::to_string).collect(),
    })
}

fn count(n: u64) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::U64,
        value: n.to_string(),
    })
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

fn project(op: Op, args: Vec<Value>) -> Project {
    let mut nodes = Vec::new();
    let mut inputs = Vec::new();
    for (i, arg) in args.into_iter().enumerate() {
        let id = format!("arg{i}");
        inputs.push(id.clone());
        nodes.push(Node {
            id,
            label: String::new(),
            op: Op::Constant(arg),
            inputs: vec![],
            after: vec![],
        });
    }
    nodes.push(Node {
        id: "test".into(),
        label: String::new(),
        op,
        inputs,
        after: vec![],
    });
    nodes.push(Node {
        id: "out".into(),
        label: String::new(),
        op: Op::Display,
        inputs: vec!["test".into()],
        after: vec![],
    });
    Project {
        schema_version: 2,
        graph: Graph { nodes },
        subgraphs: vec![],
        layout: Default::default(),
    }
}

fn eval(op: Op, args: Vec<Value>) -> Result<Value, Diagnostic> {
    Ok(run_project(&project(op, args), 1)?
        .outputs
        .remove("out")
        .unwrap())
}

#[test]
fn saved_project_reopens_with_distinct_text_and_byte_results() {
    let p = sample();
    let outputs = run_project(&p, 1).unwrap().outputs;
    assert_eq!(outputs["decoded"], text("A😀B"));
    assert_eq!(outputs["characters"], count(3));
    assert_eq!(outputs["size"], count(6));
    assert_eq!(outputs["emoji"], text("😀"));
    assert_eq!(outputs["encoded"], bytes(&[240, 159, 152, 128]));
    assert_eq!(outputs["first_byte"], bytes(&[240]));
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, outputs);
}

#[test]
fn invalid_sequence_stops_before_text_consumers() {
    let mut p = sample();
    p.graph.nodes.iter_mut().find(|n| n.id == "raw").unwrap().op =
        Op::Constant(bytes(&[65, 255, 159, 152, 128, 66]));
    let mut started = Vec::new();
    let err = debug_project(&p, &mut |event| {
        started.push(event.node.id.clone());
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("UTF8", "decode byte=1"));
    assert!(!started.iter().any(|id| matches!(
        id.as_str(),
        "decoded" | "slice" | "emoji" | "encode" | "encoded" | "scalars" | "bytes"
    )));
    assert_eq!(run_project(&p, 4).unwrap_err(), err);
    for raw in [&[65, 255][..], &[65, 240, 159], &[65, 227, 65, 130]] {
        assert_eq!(
            eval(Op::Utf8Decode, vec![bytes(raw)]),
            Err(Diagnostic::new("UTF8", "test byte=1"))
        );
    }
}

#[test]
fn no_normalization_bom_removal_or_added_terminator() {
    for (s, scalars, size) in [
        ("", 0, 0),
        ("AあB", 3, 5),
        ("Aあ😀", 3, 8),
        ("e\u{301}", 2, 3),
        ("é", 1, 2),
        ("\u{feff}あ\0", 3, 7),
    ] {
        assert_eq!(
            eval(Op::ScalarCount, vec![text(s)]).unwrap(),
            count(scalars)
        );
        assert_eq!(eval(Op::Utf8Size, vec![text(s)]).unwrap(), count(size));
        let encoded = eval(Op::Utf8Encode, vec![text(s)]).unwrap();
        assert_eq!(encoded, bytes(s.as_bytes()));
        assert_eq!(eval(Op::Utf8Decode, vec![encoded]).unwrap(), text(s));
        for (op, n) in [(Op::Length, scalars), (Op::ByteLength, size)] {
            let mut old = project(op, vec![text(s)]);
            old.schema_version = 1;
            assert_eq!(
                run_project(&old, 1).unwrap().outputs["out"],
                Value::Number(n as f64)
            );
        }
    }
}

#[test]
fn sliced_bytes_are_not_implicitly_decoded() {
    let slice = |op, input, n| eval(op, vec![input, count(1), count(n)]).unwrap();
    assert_eq!(slice(Op::TextSlice, text("A😀計"), 2), text("😀計"));
    assert_eq!(slice(Op::TextSlice, text("AあB"), 1), text("あ"));
    let lead = slice(Op::ByteSlice, bytes("AあB".as_bytes()), 1);
    assert_eq!(lead, bytes(&[0xe3]));
    assert_eq!(
        eval(Op::Utf8Decode, vec![lead]),
        Err(Diagnostic::new("UTF8", "test byte=0"))
    );
}

#[test]
fn slices_allow_empty_tail_but_reject_overrun_and_integer_overflow() {
    for (op, input, end, empty) in [
        (Op::TextSlice, text("A😀計"), 3, text("")),
        (Op::ByteSlice, bytes("A😀計".as_bytes()), 8, bytes(&[])),
    ] {
        let slice = |i, n| eval(op.clone(), vec![input.clone(), count(i), count(n)]);
        assert_eq!(slice(end, 0).unwrap(), empty);
        for (i, n) in [(end, 1), (end + 1, 0), (1, u64::MAX), (u64::MAX, 1)] {
            assert_eq!(slice(i, n).unwrap_err().code, "INDEX");
        }
    }
}

#[test]
fn v2_only_operations_validate_arity_and_exact_input_types() {
    for op in [
        Op::Utf8Decode,
        Op::Utf8Encode,
        Op::ScalarCount,
        Op::Utf8Size,
        Op::TextSlice,
        Op::ByteSlice,
    ] {
        let mut p = project(op, vec![]);
        assert_eq!(validate_project(&p).unwrap_err().code, "ARITY");
        p.schema_version = 1;
        assert_eq!(validate_project(&p).unwrap_err().code, "VERSION");
    }
    for (op, args) in [
        (Op::Utf8Decode, vec![Value::Array(vec![65.])]),
        (
            Op::Utf8Decode,
            vec![Value::Vector(Vector {
                dtype: Kind::U16,
                values: vec!["65".into()],
            })],
        ),
        (Op::Utf8Encode, vec![bytes(&[65])]),
        (Op::ScalarCount, vec![bytes(&[65])]),
        (Op::Utf8Size, vec![bytes(&[65])]),
        (Op::TextSlice, vec![text("a"), Value::Number(0.), count(1)]),
        (
            Op::ByteSlice,
            vec![bytes(&[65]), count(0), Value::Number(1.)],
        ),
        (Op::ByteSlice, vec![text("a"), count(0), count(1)]),
    ] {
        assert_eq!(
            validate_project(&project(op, args)).unwrap_err().code,
            "TYPE"
        );
    }
}
