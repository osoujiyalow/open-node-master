//! SUB-002..004. Bind stable IDs, then materialize every positional input.
#![forbid(unsafe_code)]

use onm_core::{
    Direction::{Input, Output},
    Kind, PortDecl, Project, Scalar, Subgraph, Type, Value, declare_ports,
};
use onm_engine::invoke_named;
use std::collections::BTreeMap;

fn int(n: i32) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::I32,
        value: n.to_string(),
    })
}

fn definitions() -> Vec<Subgraph> {
    Project::read(
        r#"{
            "schema_version":2,"graph":{"nodes":[]},"layout":{},
            "subgraphs":[{"id":"計測","version":1,"output":"count","exports":["disabled","twice"],
                "graph":{"nodes":[
                    {"id":"p","op":{"param":{"index":2,"ty":"number"}}},
                    {"id":"offset","op":{"param":{"index":0,"ty":{"scalar":"i32"},
                        "default":{"dtype":"i32","value":"5"}}}},
                    {"id":"enable","op":{"param":{"index":1,"ty":"bool"}}},
                    {"id":"zero","op":{"constant":{"dtype":"i32","value":"0"}}},
                    {"id":"count","op":"add","inputs":["offset","zero"]},
                    {"id":"disabled","op":"bool_not","inputs":["enable"]},
                    {"id":"twice","op":"add","inputs":["p","p"]}
                ]}}
            ]
        }"#
        .as_bytes(),
    )
    .unwrap()
    .subgraphs
}

fn ports() -> Vec<PortDecl> {
    // Deliberately interleave directions and reverse output order. Neither
    // declaration order nor lexical ID order matches the Param indices.
    [
        ("p", "温度", Input, Type::Number),
        ("twice", "Twice", Output, Type::Number),
        ("enable", "Enable", Input, Type::Bool),
        ("disabled", "Disabled", Output, Type::Bool),
        ("count", "Count", Output, Type::Scalar(Kind::I32)),
        ("offset", "Offset", Input, Type::Scalar(Kind::I32)),
    ]
    .into_iter()
    .map(|(id, label, direction, ty)| PortDecl {
        id: id.into(),
        label: label.into(),
        direction,
        ty,
    })
    .collect()
}

fn bindings() -> BTreeMap<String, Value> {
    BTreeMap::from([
        ("enable".into(), Value::Bool(false)),
        ("p".into(), Value::Number(3.0)),
    ])
}

#[test]
fn renamed_label_preserves_binding_and_omitted_leading_argument_uses_its_default() {
    let defs = definitions();
    let key = defs[0].key();
    let mut declarations = ports();
    for label in ["温度", "試料温度"] {
        declarations[0].label = label.into();
        let signature = declare_ports(&defs, &key, &declarations).unwrap();
        assert_eq!(signature.ports(), declarations);
        assert_eq!(signature.key(), &key);
        let supplied = bindings();
        assert_eq!(
            signature.bind(&supplied).unwrap(),
            [int(5), Value::Bool(false), Value::Number(3.0)]
        );
        let call = invoke_named(&defs, &key, &declarations, &supplied, 42, 2).unwrap();
        assert_eq!(call.call_id, 42);
        assert_eq!(call.output, int(5));
        assert_eq!(
            call.exports,
            BTreeMap::from([
                ("disabled".into(), Value::Bool(true)),
                ("twice".into(), Value::Number(6.0))
            ])
        );
    }
}

#[test]
fn explicit_zero_and_false_are_connected_but_invalid_sources_never_fall_back() {
    let defs = definitions();
    let key = defs[0].key();
    let ports = ports();
    let mut supplied = bindings();
    supplied.insert("offset".into(), int(0));
    supplied.insert("p".into(), Value::Number(0.0));
    let call = |values: &BTreeMap<String, Value>| invoke_named(&defs, &key, &ports, values, 9, 1);
    let valid = call(&supplied).unwrap();
    assert_eq!(valid.output, int(0));
    assert_eq!(valid.exports["disabled"], Value::Bool(true));
    assert_eq!(valid.exports["twice"], Value::Number(0.0));
    supplied.insert("offset".into(), Value::Number(0.0));
    let wrong = call(&supplied).unwrap_err();
    assert_eq!(wrong.code, "TYPE");
    assert!(wrong.node.contains("offset"), "{wrong:?}");
    supplied.remove("offset");
    supplied.remove("enable");
    let missing = call(&supplied).unwrap_err();
    assert_eq!(missing.code, "ARITY");
    assert!(missing.node.contains("enable"), "{missing:?}");
    let absent = call(&BTreeMap::new()).unwrap_err();
    assert_eq!(absent.code, "ARITY");
    assert!(
        absent.node.contains("enable") && absent.node.contains('p'),
        "{absent:?}"
    );
    assert!(!absent.node.contains("offset"));
}

#[test]
fn reject_duplicate_ids_wrong_direction_and_wrong_type_before_invocation() {
    let defs = definitions();
    let key = defs[0].key();
    let mut duplicate = ports();
    duplicate.push(PortDecl {
        id: "p".into(),
        label: "出力".into(),
        direction: Output,
        ty: Type::Number,
    });
    let mut wrong_direction = ports();
    wrong_direction[0].direction = Output;
    let mut wrong_type = ports();
    wrong_type[0].ty = Type::Text;
    for (declarations, code) in [
        (duplicate, "DUPLICATE_ID"),
        (wrong_direction, "TYPE"),
        (wrong_type, "TYPE"),
    ] {
        let error = declare_ports(&defs, &key, &declarations).expect_err("invalid signature");
        assert_eq!(error.code, code);
        assert!(error.node.contains('p'), "{error:?}");
    }
}

#[test]
fn malformed_default_is_rejected_even_when_the_port_would_be_connected() {
    let mut defs = definitions();
    let onm_core::Op::Param { default, .. } = &mut defs[0].graph.nodes[1].op else {
        unreachable!()
    };
    *default = Some(Value::Bool(false));
    let error = declare_ports(&defs, &defs[0].key(), &ports()).expect_err("invalid default");
    assert_eq!(error.code, "TYPE");
    assert!(error.node.contains("offset"), "{error:?}");
}

#[test]
fn a_failed_optional_producer_prevents_body_entry_instead_of_selecting_five() {
    let defs = definitions();
    let mut sources: BTreeMap<_, _> = bindings().into_iter().map(|(id, v)| (id, Ok(v))).collect();
    let failure = onm_core::Diagnostic::new("DIV_ZERO", "source");
    sources.insert("offset".into(), Err(failure.clone()));
    assert_eq!(
        onm_engine::invoke_connected(&defs, &defs[0].key(), &ports(), sources, 10, 1).unwrap_err(),
        failure
    );
}
