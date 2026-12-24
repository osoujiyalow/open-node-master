//! Declarative packages. Inspect and package graph definitions without invoking them.
use onm_core::{Diagnostic, GraphRef, Op, Project, Subgraph, Type, parse_unique_json};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

// Follow every possible call site, including cleanup, even if the corresponding
// loop is statically empty. Use an explicit worklist for untrusted input.
fn closure<'a>(defs: &'a [Subgraph], entry: &GraphRef) -> Result<Vec<&'a Subgraph>, Diagnostic> {
    let mut by_key = BTreeMap::new();
    for d in defs {
        if by_key.insert(d.key(), d).is_some() {
            return Err(Diagnostic::new("DUPLICATE_GRAPH", &d.id));
        }
    }
    let mut seen = BTreeSet::new();
    let mut stack = vec![entry];
    while let Some(key) = stack.pop() {
        if !seen.insert(key) {
            continue;
        }
        let d = by_key
            .get(key)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))?;
        for node in &d.graph.nodes {
            match &node.op {
                Op::Call(target)
                | Op::ForLoop { body: target, .. }
                | Op::WhileLoop { body: target, .. } => stack.push(target),
                Op::Branch {
                    when_true,
                    when_false,
                } => stack.extend([when_true, when_false]),
                Op::TextBranch { arms, default } => {
                    stack.extend(arms.values());
                    stack.push(default);
                }
                Op::Sequence { steps, cleanup } => stack.extend(steps.iter().chain(cleanup)),
                _ => {}
            }
        }
    }
    Ok(seen.into_iter().map(|key| by_key[key]).collect())
}

const MAX_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub sdk: u32,
    pub id: String,
    pub version: u32,
    pub ja: String,
    pub en: String,
    pub permissions: Vec<String>,
    pub entry: GraphRef,
    pub project: Project,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Signature {
    /// Positional arguments including those with defaults.
    pub inputs: Vec<Type>,
    /// Primary output followed by additional ports in declaration order.
    pub outputs: Vec<Type>,
}

fn invalid(path: &str) -> Diagnostic {
    Diagnostic::new("SDK", path)
}

impl Package {
    /// Check original bytes before decoding so no duplicated JSON member can
    /// overwrite a permission, reference, label or node in the manifest.
    pub fn read(bytes: &[u8]) -> Result<Self, Diagnostic> {
        if bytes.len() > MAX_BYTES {
            return Err(Diagnostic::new("LIMIT", "/"));
        }
        std::str::from_utf8(bytes)
            .map_err(|e| Diagnostic::new("UTF8", &format!("byte {}", e.valid_up_to())))?;
        let raw = parse_unique_json(bytes).map_err(|e| {
            Diagnostic::new("JSON", &format!("line {} column {}", e.line(), e.column()))
        })?;
        if !raw.is_object() || !raw["entry"].is_object() {
            return Err(Diagnostic::new("JSON", "/entry"));
        }
        let package: Self =
            serde_json::from_value(raw).map_err(|_| Diagnostic::new("JSON", "/"))?;
        package.validate()?;
        Ok(package)
    }

    fn checked_types(&self) -> Result<BTreeMap<String, Type>, Diagnostic> {
        if self.sdk != 1 {
            return Err(Diagnostic::new("VERSION", "/sdk"));
        }
        if self.version == 0 {
            return Err(Diagnostic::new("VERSION", "/version"));
        }
        if self.id.is_empty()
            || self.id.len() > 64
            || !self.id.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
            })
        {
            return Err(invalid("/id"));
        }
        for (path, label) in [("/ja", &self.ja), ("/en", &self.en)] {
            if label.trim().is_empty() || label.chars().any(char::is_control) {
                return Err(invalid(path));
            }
        }
        if self.permissions != ["pure"] {
            return Err(Diagnostic::new("PERMISSION", "/permissions"));
        }
        if self.project.schema_version != 2 {
            return Err(Diagnostic::new("VERSION", "/project/schema_version"));
        }
        if !self.project.graph.nodes.is_empty() {
            return Err(invalid("/project/graph"));
        }
        if !self.project.layout.is_empty() {
            return Err(invalid("/project/layout"));
        }
        if serde_json::to_vec(self).map_err(|_| invalid("/"))?.len() > MAX_BYTES {
            return Err(Diagnostic::new("LIMIT", "/"));
        }
        let defs = &self.project.subgraphs;
        if closure(defs, &self.entry)?.len() != defs.len() {
            return Err(invalid("/project/subgraphs"));
        }
        // The core checks signatures, cycles, stop conditions, parameter
        // indices and types for every definition without evaluating a node.
        onm_core::public_types(defs, &self.entry)
    }

    pub fn validate(&self) -> Result<(), Diagnostic> {
        self.checked_types().map(|_| ())
    }

    pub fn signature(&self) -> Result<Signature, Diagnostic> {
        let types = self.checked_types()?;
        let def = self
            .project
            .subgraphs
            .iter()
            .find(|d| d.id == self.entry.id && d.version == self.entry.version)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &self.entry.id))?;
        let mut inputs: Vec<_> = def
            .graph
            .nodes
            .iter()
            .filter_map(|node| match &node.op {
                Op::Param { index, ty, .. } => Some((*index, *ty)),
                _ => None,
            })
            .collect();
        inputs.sort_unstable_by_key(|(index, _)| *index);
        let outputs = std::iter::once(&def.output)
            .chain(&def.exports)
            .map(|id| {
                types
                    .get(id)
                    .copied()
                    .ok_or_else(|| Diagnostic::new("OUTPUT", id))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Signature {
            inputs: inputs.into_iter().map(|(_, ty)| ty).collect(),
            outputs,
        })
    }
}

/// Pack only the selected, fixed-version definition and its transitive dependencies.
/// Host layouts, converter metadata, input examples and unrelated definitions stay local.
pub fn pack(
    project: &Project,
    entry: &GraphRef,
    id: &str,
    version: u32,
    ja: &str,
    en: &str,
) -> Result<Package, Diagnostic> {
    onm_core::validate_project(project)?;
    let subgraphs = closure(&project.subgraphs, entry)?
        .into_iter()
        .cloned()
        .collect();
    let package = Package {
        sdk: 1,
        id: id.into(),
        version,
        ja: ja.into(),
        en: en.into(),
        permissions: vec!["pure".into()],
        entry: entry.clone(),
        project: Project {
            schema_version: 2,
            graph: onm_core::Graph { nodes: vec![] },
            subgraphs,
            layout: BTreeMap::new(),
        },
    };
    package.validate()?;
    Ok(package)
}

#[cfg(test)]
mod tests {
    use super::*;
    use onm_core::{Graph, Node};
    use serde_json::json;

    fn inspection() -> Package {
        let p = Project::read(include_bytes!("../../../examples/phase25/inspection.onm")).unwrap();
        pack(
            &p,
            &p.subgraphs[0].key(),
            "tool.lab-1_demo",
            2,
            "温度判定",
            "Inspection",
        )
        .unwrap()
    }

    #[test]
    fn manifest_roundtrip_retains_default_and_public_output_order() {
        let p = inspection();
        let data = serde_json::to_vec_pretty(&p).unwrap();
        let q = Package::read(&data).unwrap();
        assert_eq!(q, p);
        assert_eq!(
            q.signature().unwrap(),
            Signature {
                inputs: vec![Type::Number, Type::Number],
                outputs: vec![Type::Number, Type::Bool],
            }
        );
        assert!(matches!(
            q.project.subgraphs[0].graph.nodes[1].op,
            Op::Param {
                default: Some(onm_core::Value::Number(25.0)),
                ..
            }
        ));
    }

    #[test]
    fn packing_excludes_host_data_and_resolves_all_branches_by_exact_version() {
        let mut source =
            Project::read(include_bytes!("../../../examples/phase25/warmup.onm")).unwrap();
        source.layout.insert("private".into(), json!("host only"));
        let mut other = source.subgraphs[0].clone();
        other.version = 2;
        source.subgraphs.push(other);
        let wrapper = Subgraph {
            id: "wrapper".into(),
            version: 1,
            graph: source.graph.clone(),
            output: "run".into(),
            exports: vec![],
            stop: None,
        };
        let entry = wrapper.key();
        source.subgraphs.push(wrapper);
        let mut p = pack(&source, &entry, "lab", u32::MAX, "試験", "Test").unwrap();
        assert!(p.project.graph.nodes.is_empty() && p.project.layout.is_empty());
        assert_eq!(p.signature().unwrap().outputs, [Type::Array]);
        let defs = &mut p.project.subgraphs;
        assert_eq!(
            defs.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(),
            [
                "approach", "heat", "readout", "reset", "setpoint", "wrapper"
            ]
        );
        assert!(defs.iter().all(|d| d.version == 1));
        defs.retain(|d| d.id != "reset");
        assert_eq!(p.validate().unwrap_err().code, "UNKNOWN_GRAPH");
    }

    #[test]
    fn closure_includes_each_branch_arm_and_default_at_its_exact_version() {
        let mut defs: Vec<_> = (1..=7)
            .map(|version| Subgraph {
                id: "候補".into(),
                version,
                graph: Graph { nodes: vec![] },
                output: "out".into(),
                exports: vec![],
                stop: None,
            })
            .collect();
        let node = |op| Node {
            id: "out".into(),
            label: String::new(),
            op,
            inputs: vec![],
            after: vec![],
        };
        let entry = defs[0].key();
        let branch = Op::Branch {
            when_true: defs[1].key(),
            when_false: defs[2].key(),
        };
        let text = Op::TextBranch {
            arms: BTreeMap::from([
                ("開始".into(), defs[3].key()),
                ("Start".into(), defs[4].key()),
            ]),
            default: defs[5].key(),
        };
        defs[0].graph.nodes.push(node(branch));
        defs[2].graph.nodes.push(node(text));
        let versions: Vec<_> = closure(&defs, &entry)
            .unwrap()
            .iter()
            .map(|d| d.version)
            .collect();
        assert_eq!(versions, [1, 2, 3, 4, 5, 6]);
        for index in 1..=5 {
            let mut missing = defs.clone();
            missing.remove(index);
            assert_eq!(closure(&missing, &entry).unwrap_err().code, "UNKNOWN_GRAPH");
        }
    }

    #[test]
    fn for_body_and_parameter_order_are_preserved_without_running() {
        let mut p = Project::read(include_bytes!("../../../examples/phase25/energy.onm")).unwrap();
        p.subgraphs[0].graph.nodes.reverse();
        let entry = p.subgraphs[0].key();
        let package = pack(&p, &entry, "energy", 1, "積算", "Integral").unwrap();
        assert_eq!(
            package.signature().unwrap().inputs,
            [Type::Number, Type::Number, Type::Array, Type::Number]
        );
        let wrapper = Subgraph {
            id: "outer".into(),
            version: 1,
            graph: p.graph.clone(),
            output: "integral".into(),
            exports: vec!["history".into()],
            stop: None,
        };
        let key = wrapper.key();
        p.subgraphs.push(wrapper);
        let package = pack(&p, &key, "outer", 1, "履歴", "History").unwrap();
        assert_eq!(package.project.subgraphs.len(), 2);
        assert_eq!(
            package.signature().unwrap().outputs,
            [Type::Number, Type::Array]
        );
    }

    #[test]
    fn malformed_manifests_and_escaped_duplicate_keys_are_rejected() {
        let p = inspection();
        let text = serde_json::to_string(&p).unwrap();
        for doc in [
            text.replacen("{", r#"{"sdk":1,"#, 1),
            text.replacen("{", r#"{"code":"unrecognized","#, 1),
            text.replacen(r#""index":0"#, r#""index":0,"\u0069ndex":1"#, 1),
            text.replacen(r#""nodes":[]"#, r#""nodes":[],"nodes":[]"#, 1),
        ] {
            assert_ne!(doc, text);
            assert_eq!(Package::read(doc.as_bytes()).unwrap_err().code, "JSON");
        }
        assert_eq!(Package::read(&[255]).unwrap_err().code, "UTF8");
        assert_eq!(
            Package::read(&vec![b' '; MAX_BYTES + 1]).unwrap_err().code,
            "LIMIT"
        );
    }

    #[test]
    fn forbid_permission_escalation_versions_and_ambiguous_names() {
        let original = inspection();
        for id in ["", "Upper", "lab/run", "lab@2", "実行", &"a".repeat(65)] {
            let mut p = original.clone();
            p.id = id.into();
            assert_eq!(p.validate().unwrap_err().node, "/id");
        }
        for (field, value, code) in [
            ("permissions", json!([]), "PERMISSION"),
            ("permissions", json!(["pure", "device"]), "PERMISSION"),
            ("permissions", json!(["pure", "pure"]), "PERMISSION"),
            ("sdk", json!(2), "VERSION"),
            ("version", json!(0), "VERSION"),
            ("ja", json!("   "), "SDK"),
            ("en", json!("abc\n"), "SDK"),
        ] {
            let mut doc = serde_json::to_value(&original).unwrap();
            doc[field] = value;
            assert_eq!(
                Package::read(&serde_json::to_vec(&doc).unwrap())
                    .unwrap_err()
                    .code,
                code
            );
        }
    }

    #[test]
    fn reject_unrelated_embedded_content_and_invalid_references() {
        let mut p = inspection();
        let mut other = p.project.subgraphs[0].clone();
        other.version += 1;
        p.project.subgraphs.push(other);
        assert_eq!(p.validate().unwrap_err().node, "/project/subgraphs");
        p.project.subgraphs.pop();
        p.project.layout.insert("unrelated".into(), json!(1));
        assert_eq!(p.validate().unwrap_err().node, "/project/layout");
        p.project.layout.clear();
        p.project.graph.nodes.push(Node {
            id: "n".into(),
            label: String::new(),
            op: Op::Array,
            inputs: vec![],
            after: vec![],
        });
        assert_eq!(p.validate().unwrap_err().node, "/project/graph");
        p.project.graph = Graph { nodes: vec![] };
        p.entry.version = 3;
        assert_eq!(p.validate().unwrap_err().code, "UNKNOWN_GRAPH");
        p.entry.version = 1;
        p.project.subgraphs[0].output = "missing".into();
        assert_eq!(p.signature().unwrap_err().code, "OUTPUT");
    }
}
