//! SUB-008. Runtime references use the exact package version and project grant.
#![forbid(unsafe_code)]

use onm_core::{GraphRef, Kind, Scalar, Type, Value};
use onm_sdk::{Package, Registry, Signature};
use std::collections::BTreeMap;

const PROJECT: &str = "実験 A";
const PACKAGE: &str = "lab.double";

fn key(version: u32) -> GraphRef {
    GraphRef {
        id: PACKAGE.into(),
        version,
    }
}

fn number(n: i32) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::I32,
        value: n.to_string(),
    })
}

fn package(version: u32) -> Package {
    // The library's own entry has a distinct ID and version. A host grant
    // addresses the signed-off package, never this internal graph directly.
    let mut p = Package::read(
        r#"{
        "sdk":1,"id":"lab.double","version":1,"ja":"倍算器","en":"Double",
        "permissions":["pure"],"entry":{"id":"倍算","version":7},
        "project":{"schema_version":2,"graph":{"nodes":[]},"layout":{},
            "subgraphs":[{"id":"倍算","version":7,"output":"double","graph":{"nodes":[
                {"id":"arg","op":{"param":{"index":0,"ty":{"scalar":"i32"}}}},
                {"id":"double","op":"add","inputs":["arg","arg"]},
                {"id":"increased","op":"greater","inputs":["double","arg"]}
            ]}}]
        }
    }"#
        .as_bytes(),
    )
    .unwrap();
    p.version = version;
    if version == 2 {
        p.project.subgraphs[0].exports.push("increased".into());
    }
    p
}

fn signature() -> Signature {
    Signature {
        inputs: vec![Type::Scalar(Kind::I32)],
        outputs: vec![Type::Scalar(Kind::I32)],
    }
}

#[test]
fn doubled_i32_obeys_full_signature_and_per_call_permission() {
    let mut registry = Registry::default();
    registry.register(package(1), true).unwrap();
    registry.enable(PROJECT, PACKAGE, 1, true).unwrap();
    let invoke = |sig: &Signature, execute| {
        registry.invoke(PROJECT, &key(1), sig, &[number(3)], execute, 25)
    };
    let result = invoke(&signature(), true).unwrap();
    assert_eq!(result.call_id, 25);
    assert_eq!(result.output, number(6));
    assert!(result.exports.is_empty());
    let mut wrong = signature();
    wrong.outputs[0] = Type::Text;
    assert_eq!(invoke(&wrong, true).unwrap_err().code, "TYPE");
    wrong = signature();
    wrong.inputs[0] = Type::Number;
    assert_eq!(invoke(&wrong, true).unwrap_err().code, "TYPE");
    assert_eq!(invoke(&signature(), false).unwrap_err().code, "DENIED");
    assert_eq!(
        registry
            .invoke(
                PROJECT,
                &key(1),
                &signature(),
                &[Value::Number(3.0)],
                true,
                26
            )
            .unwrap_err()
            .code,
        "TYPE"
    );
    assert_eq!(invoke(&signature(), true).unwrap(), result);
}

#[test]
fn registration_is_not_a_grant_and_switching_versions_revokes_the_old_one() {
    let mut registry = Registry::default();
    let error = |r: &Registry, project, version| {
        r.invoke(project, &key(version), &signature(), &[number(3)], true, 1)
            .unwrap_err()
            .code
    };
    assert_eq!(error(&registry, PROJECT, 1), "UNKNOWN_GRAPH");
    registry.register(package(1), true).unwrap();
    registry.register(package(2), true).unwrap();
    assert_eq!(error(&registry, PROJECT, 1), "DENIED");
    registry.enable(PROJECT, PACKAGE, 1, true).unwrap();
    assert_eq!(error(&registry, "実験 B", 1), "DENIED");
    assert_eq!(error(&registry, PROJECT, 2), "DENIED");
    assert_eq!(error(&registry, PROJECT, 7), "UNKNOWN_GRAPH");
    registry.enable(PROJECT, PACKAGE, 2, true).unwrap();
    assert_eq!(error(&registry, PROJECT, 1), "DENIED");
    registry.disable(PROJECT, PACKAGE, 2).unwrap();
    assert_eq!(error(&registry, PROJECT, 2), "DENIED");
    registry.remove(PACKAGE, 2, true).unwrap();
    assert_eq!(error(&registry, PROJECT, 2), "UNKNOWN_GRAPH");
}

#[test]
fn declared_exports_are_required_in_order_and_returned_by_name() {
    let mut registry = Registry::default();
    registry.register(package(2), true).unwrap();
    registry.enable(PROJECT, PACKAGE, 2, true).unwrap();
    let invoke = |sig: &Signature| registry.invoke(PROJECT, &key(2), sig, &[number(3)], true, 19);
    let mut sig = signature();
    assert_eq!(invoke(&sig).unwrap_err().code, "TYPE");
    sig.outputs.push(Type::Text);
    assert_eq!(invoke(&sig).unwrap_err().code, "TYPE");
    sig.outputs[1] = Type::Bool;
    let result = invoke(&sig).unwrap();
    assert_eq!(result.call_id, 19);
    assert_eq!(result.output, number(6));
    assert_eq!(
        result.exports,
        BTreeMap::from([("increased".into(), Value::Bool(true))])
    );
    sig.outputs.reverse();
    assert_eq!(invoke(&sig).unwrap_err().code, "TYPE");
}
