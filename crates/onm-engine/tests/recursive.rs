//! SUB-001 / SUB-009. Versioned recursion, shared depth and atomic registration.
#![forbid(unsafe_code)]

use onm_core::{Graph, GraphRef, Node, Op, Subgraph, Type, Value};
use onm_engine::{RecursiveDef, RecursiveLibrary};

fn key(id: &str, version: u32) -> GraphRef {
    GraphRef {
        id: id.into(),
        version,
    }
}

fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
    Node {
        id: id.into(),
        label: String::new(),
        op,
        inputs: inputs.iter().map(|s| (*s).into()).collect(),
        after: vec![],
    }
}

fn body(id: &str, args: &[&str], mut work: Vec<Node>, output: &str) -> Subgraph {
    let mut nodes: Vec<_> = args
        .iter()
        .enumerate()
        .map(|(index, name)| {
            node(
                name,
                Op::Param {
                    index,
                    ty: Type::Number,
                    default: None,
                },
                &[],
            )
        })
        .collect();
    nodes.append(&mut work);
    Subgraph {
        id: id.into(),
        version: 1,
        graph: Graph { nodes },
        output: output.into(),
        exports: vec![],
        stop: None,
    }
}

fn constant(id: &str, n: f64) -> Node {
    node(id, Op::Constant(Value::Number(n)), &[])
}

fn zero_guard(args: &[&str]) -> Subgraph {
    body(
        "zero",
        args,
        vec![constant("z", 0.0), node("done", Op::Equal, &["n", "z"])],
        "done",
    )
}

fn countdown() -> Subgraph {
    body(
        "down",
        &["n"],
        vec![
            constant("one", 1.0),
            node("next", Op::Subtract, &["n", "one"]),
        ],
        "next",
    )
}

fn recursive(name: &str, version: u32, base: &str) -> RecursiveDef {
    RecursiveDef {
        key: key(name, version),
        guard: key("zero", 1),
        base: key(base, 1),
        descend: key("down", 1),
        target: key(name, version),
        combine: key("times", 1),
    }
}

fn unary_bodies() -> Vec<Subgraph> {
    vec![
        zero_guard(&["n"]),
        body("unit", &["n"], vec![constant("one", 1.0)], "one"),
        countdown(),
        body(
            "times",
            &["n", "child"],
            vec![node("product", Op::Multiply, &["n", "child"])],
            "product",
        ),
    ]
}

#[test]
fn factorial_counts_the_initial_frame_and_recovers_after_depth_failure() {
    let mut library = RecursiveLibrary::new(unary_bodies()).unwrap();
    library
        .register(vec![recursive("階乗", 1, "unit")])
        .unwrap();
    let invoke = |n, limit| library.invoke(&key("階乗", 1), vec![Value::Number(n)], limit);
    assert_eq!(invoke(0.0, 0).unwrap_err().code, "ARGUMENT");
    assert_eq!(invoke(0.0, 1).unwrap(), Value::Number(1.0));
    assert_eq!(invoke(3.0, 4).unwrap(), Value::Number(6.0));
    assert_eq!(invoke(3.0, 3).unwrap_err().code, "DEPTH");
    assert_eq!(invoke(3.0, 4).unwrap(), Value::Number(6.0));
}

#[test]
fn mutual_recursion_forwards_descend_exports_and_shares_one_limit() {
    // The child receives (n - 1, acc + n). Different bases identify which
    // member finished; a local depth reset on every edge would miss the limit.
    let args = ["n", "acc"];
    let mut down = body(
        "down",
        &args,
        vec![
            constant("one", 1.0),
            node("next", Op::Subtract, &["n", "one"]),
            node("sum", Op::Add, &["acc", "n"]),
        ],
        "next",
    );
    down.exports.push("sum".into());
    let mut library = RecursiveLibrary::new(vec![
        zero_guard(&args),
        down,
        body("plain", &args, vec![], "acc"),
        body(
            "marked",
            &args,
            vec![
                constant("mark", 100.0),
                node("tag", Op::Add, &["acc", "mark"]),
            ],
            "tag",
        ),
        body("times", &["n", "acc", "child"], vec![], "child"),
    ])
    .unwrap();
    let mut a = recursive("A", 1, "plain");
    let mut b = recursive("B", 2, "marked");
    a.target = key("B", 2);
    b.target = key("A", 1);
    library.register(vec![b, a]).unwrap();
    let invoke = |n, limit| {
        library.invoke(
            &key("A", 1),
            vec![Value::Number(n), Value::Number(10.0)],
            limit,
        )
    };
    assert_eq!(invoke(2.0, 3).unwrap(), Value::Number(13.0));
    assert_eq!(invoke(3.0, 4).unwrap(), Value::Number(116.0));
    assert_eq!(invoke(3.0, 3).unwrap_err().code, "DEPTH");
}

#[test]
fn versioned_gain_survives_rejected_batches_without_partial_registration() {
    let mut bodies = unary_bodies();
    bodies.push(body(
        "always",
        &["n"],
        vec![node("done", Op::Constant(Value::Bool(true)), &[])],
        "done",
    ));
    for (id, factor) in [("double", 2.0), ("triple", 3.0)] {
        bodies.push(body(
            id,
            &["n"],
            vec![
                constant("factor", factor),
                node("out", Op::Multiply, &["n", "factor"]),
            ],
            "out",
        ));
    }
    let gain = |version, base| {
        let mut d = recursive("g", version, base);
        d.guard = key("always", 1);
        d
    };
    let mut library = RecursiveLibrary::new(bodies).unwrap();
    let invoke = |lib: &RecursiveLibrary, version| {
        lib.invoke(&key("g", version), vec![Value::Number(4.0)], 1)
    };
    library
        .register(vec![gain(1, "double"), gain(2, "triple")])
        .unwrap();
    assert_eq!(invoke(&library, 1).unwrap(), Value::Number(8.0));
    assert_eq!(invoke(&library, 2).unwrap(), Value::Number(12.0));
    let mut dangling = gain(4, "double");
    dangling.target = key("g", 99);
    for (batch, code) in [
        (vec![gain(3, "double"), dangling], "UNKNOWN_GRAPH"),
        (
            vec![gain(3, "double"), gain(1, "triple")],
            "DUPLICATE_GRAPH",
        ),
        (
            vec![gain(3, "double"), gain(3, "triple")],
            "DUPLICATE_GRAPH",
        ),
    ] {
        assert_eq!(library.register(batch).unwrap_err().code, code);
        assert!(invoke(&library, 3).is_err());
        assert!(invoke(&library, 4).is_err());
        assert_eq!(invoke(&library, 1).unwrap(), Value::Number(8.0));
        assert_eq!(invoke(&library, 2).unwrap(), Value::Number(12.0));
    }
    library.register(vec![gain(3, "triple")]).unwrap();
    assert_eq!(invoke(&library, 3).unwrap(), Value::Number(12.0));
}

#[test]
fn additional_ports_are_only_allowed_on_the_descent_role() {
    for id in ["zero", "unit", "times"] {
        let mut defs = unary_bodies();
        defs.iter_mut()
            .find(|d| d.id == id)
            .unwrap()
            .exports
            .push("n".into());
        let mut library = RecursiveLibrary::new(defs).unwrap();
        assert_eq!(
            library
                .register(vec![recursive("階乗", 1, "unit")])
                .unwrap_err()
                .code,
            "OUTPUT"
        );
    }
}

#[test]
fn deep_nonterminating_input_stops_without_using_the_native_call_stack() {
    let mut library = RecursiveLibrary::new(unary_bodies()).unwrap();
    library
        .register(vec![recursive("階乗", 1, "unit")])
        .unwrap();
    let err = library
        .invoke(&key("階乗", 1), vec![Value::Number(-1.)], 4096)
        .unwrap_err();
    assert_eq!(err.code, "DEPTH");
}
