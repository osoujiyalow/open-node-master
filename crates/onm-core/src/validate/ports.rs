//! Strict named host ports. Ordinary graph calls remain positional and may
//! still publish a parameter directly as an output.
use super::public_types;
use crate::{Diagnostic, GraphRef, Op, Subgraph, Type, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortDecl {
    pub id: String,
    pub label: String,
    pub direction: Direction,
    pub ty: Type,
}

#[derive(Clone, Debug)]
pub struct PortSignature {
    key: GraphRef,
    ports: Vec<PortDecl>,
    // Positional order, independent of declaration and storage order.
    inputs: Vec<(String, Option<Value>)>,
}

fn missing_ports(key: &GraphRef, missing: &[&str]) -> Diagnostic {
    let ids = serde_json::to_string(missing).expect("string IDs are JSON serializable");
    Diagnostic::new("ARITY", &format!("{} missing={ids}", key.id))
}

/// Verify every public ID, direction and type against the exact definition.
pub fn declare_ports(
    defs: &[Subgraph],
    key: &GraphRef,
    ports: &[PortDecl],
) -> Result<PortSignature, Diagnostic> {
    let outputs = public_types(defs, key)?;
    let def = defs
        .iter()
        .find(|d| d.id == key.id && d.version == key.version)
        .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))?;
    let mut actual = BTreeMap::new();
    let mut inputs = Vec::new();
    for n in &def.graph.nodes {
        if let Op::Param { index, ty, default } = &n.op {
            if *ty == Type::Scalar(crate::Kind::F64) {
                return Err(Diagnostic::new("TYPE", &n.id));
            }
            actual.insert(n.id.as_str(), (Direction::Input, *ty));
            inputs.push((*index, &n.id, default));
        }
    }
    for (id, ty) in &outputs {
        if actual
            .insert(id.as_str(), (Direction::Output, *ty))
            .is_some()
        {
            return Err(Diagnostic::new("DUPLICATE_ID", id));
        }
    }
    let mut seen = BTreeSet::new();
    for port in ports {
        if !seen.insert(port.id.as_str()) {
            return Err(Diagnostic::new("DUPLICATE_ID", &port.id));
        }
    }
    for port in ports {
        let expected = actual
            .remove(port.id.as_str())
            .ok_or_else(|| Diagnostic::new("UNKNOWN_NODE", &port.id))?;
        if expected != (port.direction, port.ty) {
            return Err(Diagnostic::new("TYPE", &port.id));
        }
    }
    if !actual.is_empty() {
        return Err(missing_ports(key, &actual.into_keys().collect::<Vec<_>>()));
    }
    inputs.sort_unstable_by_key(|p| p.0);
    Ok(PortSignature {
        key: key.clone(),
        ports: ports.to_vec(),
        inputs: inputs
            .into_iter()
            .map(|(_, id, default)| (id.clone(), default.clone()))
            .collect(),
    })
}

impl PortSignature {
    pub fn key(&self) -> &GraphRef {
        &self.key
    }

    pub fn ports(&self) -> &[PortDecl] {
        &self.ports
    }

    /// Supply defaults only for absent keys. Resolve fallible producers before
    /// binding; a failed producer must not be represented as a missing key.
    pub fn bind(&self, bindings: &BTreeMap<String, Value>) -> Result<Vec<Value>, Diagnostic> {
        let ports: BTreeMap<_, _> = self.ports.iter().map(|p| (p.id.as_str(), p)).collect();
        for (id, value) in bindings {
            let error = |code| Diagnostic::new(code, id);
            let port = ports
                .get(id.as_str())
                .ok_or_else(|| error("UNKNOWN_NODE"))?;
            if port.direction != Direction::Input || port.ty != value.ty() {
                return Err(error("TYPE"));
            }
            if matches!(value,Value::Number(x) if !x.is_finite())
                || matches!(value, Value::Array(xs) if xs.iter().any(|x| !x.is_finite()))
            {
                return Err(error("NON_FINITE"));
            }
            value.check_typed().map_err(error)?;
        }
        let mut args = Vec::with_capacity(self.inputs.len());
        let mut missing = Vec::new();
        for (id, default) in &self.inputs {
            match bindings.get(id).or(default.as_ref()) {
                Some(value) => args.push(value),
                None => missing.push(id.as_str()),
            }
        }
        if !missing.is_empty() {
            return Err(missing_ports(&self.key, &missing));
        }
        Ok(args.into_iter().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Scalar};

    fn sample() -> (Subgraph, Vec<PortDecl>) {
        let d = serde_json::from_str(
            r#"{
            "id":"sensor","version":2,"graph":{"nodes":[
                {"id":"enable","op":{"param":{"index":2,"ty":"bool"}}},
                {"id":"gain","op":{"param":{"index":1,"ty":{"scalar":"i32"},
                    "default":{"dtype":"i32","value":"5"}}}},
                {"id":"p","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"out","op":"display","inputs":["p"]},
                {"id":"flag","op":"display","inputs":["enable"]}
            ]},"output":"out","exports":["flag"]
        }"#,
        )
        .unwrap();
        let ports = [
            ("flag", Direction::Output, Type::Bool),
            ("out", Direction::Output, Type::Number),
            ("enable", Direction::Input, Type::Bool),
            ("gain", Direction::Input, Type::Scalar(Kind::I32)),
            ("p", Direction::Input, Type::Number),
        ]
        .into_iter()
        .map(|(id, direction, ty)| PortDecl {
            id: id.into(),
            label: id.into(),
            direction,
            ty,
        })
        .collect();
        (d, ports)
    }

    fn int(value: &str) -> Value {
        Value::Typed(Scalar {
            dtype: Kind::I32,
            value: value.into(),
        })
    }

    #[test]
    fn reject_noncanonical_f64_even_if_the_declaration_agrees() {
        let (mut def, mut ports) = sample();
        let key = def.key();
        let invalid = Type::Scalar(Kind::F64);
        let node = def.graph.nodes.iter_mut().find(|n| n.id == "p").unwrap();
        let Op::Param { ty, .. } = &mut node.op else {
            unreachable!()
        };
        *ty = invalid;
        ports.iter_mut().find(|p| p.id == "p").unwrap().ty = invalid;
        assert_eq!(
            declare_ports(&[def], &key, &ports).unwrap_err(),
            Diagnostic::new("TYPE", "p")
        );
    }

    #[test]
    fn id_binding_keeps_false_and_zero_and_fills_only_omitted_defaults() {
        let (def, mut ports) = sample();
        let key = def.key();
        ports[4].label = "試料温度".into();
        let signature = declare_ports(&[def], &key, &ports).unwrap();
        assert_eq!(signature.ports(), ports);
        let mut bindings = BTreeMap::new();
        let missing = signature.bind(&bindings).unwrap_err();
        assert_eq!(missing.code, "ARITY");
        assert!(missing.node.contains(r#"["p","enable"]"#));
        bindings.insert("p".into(), Value::Number(0.));
        bindings.insert("enable".into(), Value::Bool(false));
        assert_eq!(
            signature.bind(&bindings).unwrap(),
            [Value::Number(0.), int("5"), Value::Bool(false)]
        );
        bindings.insert("gain".into(), int("0"));
        assert_eq!(signature.bind(&bindings).unwrap()[1], int("0"));
        bindings.insert("gain".into(), int("bad"));
        assert_eq!(
            signature.bind(&bindings).unwrap_err(),
            Diagnostic::new("NUM_RANGE", "gain")
        );
    }

    #[test]
    fn rejects_ambiguous_and_incomplete_contracts_without_changing_legacy_rules() {
        let (mut def, mut ports) = sample();
        let key = def.key();
        let check = |ports: &[PortDecl]| {
            declare_ports(std::slice::from_ref(&def), &key, ports).unwrap_err()
        };
        assert_eq!(check(&ports[1..]).code, "ARITY");
        ports[0].direction = Direction::Input;
        assert_eq!(check(&ports), Diagnostic::new("TYPE", "flag"));
        ports[0].id = "private".into();
        assert_eq!(check(&ports), Diagnostic::new("UNKNOWN_NODE", "private"));
        ports[0].id = "out".into();
        assert_eq!(check(&ports), Diagnostic::new("DUPLICATE_ID", "out"));
        def.output = "p".into();
        let defs = [def];
        assert!(public_types(&defs, &key).is_ok());
        assert_eq!(
            declare_ports(&defs, &key, &[]).unwrap_err(),
            Diagnostic::new("DUPLICATE_ID", "p")
        );
    }
}
