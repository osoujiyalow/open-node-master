//! Local registry for pure ONM subgraphs. No dynamic code loading or device I/O.
mod dynamic;
use crate::Package;
use onm_core::{Diagnostic, GraphRef, Node, Op, Project, Subgraph, Value, validate_project};
use std::collections::{BTreeMap, BTreeSet};

/// Qualify graph references but never local producer IDs, ports or wires.
/// The package must already have been validated independently of its host.
fn qualify(def: &mut Subgraph, prefix: &str) {
    let rewrite = |target: &mut GraphRef| target.id.insert_str(0, prefix);
    def.id.insert_str(0, prefix);
    for node in &mut def.graph.nodes {
        match &mut node.op {
            Op::Call(target)
            | Op::ForLoop { body: target, .. }
            | Op::WhileLoop { body: target, .. } => rewrite(target),
            Op::Branch {
                when_true,
                when_false,
            } => {
                rewrite(when_true);
                rewrite(when_false);
            }
            Op::TextBranch { arms, default } => {
                for target in arms.values_mut() {
                    rewrite(target);
                }
                rewrite(default);
            }
            Op::Sequence { steps, cleanup } => {
                for target in steps.iter_mut().chain(cleanup) {
                    rewrite(target);
                }
            }
            _ => {}
        }
    }
}

fn node(id: &str, op: Op, inputs: Vec<String>) -> Node {
    Node {
        id: id.into(),
        label: String::new(),
        op,
        inputs,
        after: vec![],
    }
}

/// Definitions are immutable after registration. A grant selects one exact
/// package version in one project and is never serialized into a project.
#[derive(Default)]
pub struct Registry {
    packages: BTreeMap<(String, u32), Package>,
    selected: BTreeMap<(String, String), u32>,
}

impl Registry {
    /// Registration never enables or executes a package.
    pub fn register(&mut self, p: Package, allow: bool) -> Result<(), Diagnostic> {
        if !allow {
            return Err(Diagnostic::new("DENIED", &p.id));
        }
        let key = (p.id.clone(), p.version);
        if self.packages.contains_key(&key) {
            return Err(Diagnostic::new("DUPLICATE_GRAPH", &p.id));
        }
        p.validate()?;
        self.packages.insert(key, p);
        Ok(())
    }

    fn get(&self, id: &str, version: u32) -> Result<&Package, Diagnostic> {
        self.packages
            .get(&(id.into(), version))
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", id))
    }

    pub fn enable(
        &mut self,
        project_id: &str,
        id: &str,
        version: u32,
        allow_pure: bool,
    ) -> Result<(), Diagnostic> {
        if project_id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", "project"));
        }
        if !allow_pure {
            return Err(Diagnostic::new("DENIED", id));
        }
        // Never silently grant future capabilities via the current pure-only switch.
        if self.get(id, version)?.permissions != ["pure"] {
            return Err(Diagnostic::new("DENIED", id));
        }
        self.selected
            .insert((project_id.into(), id.into()), version);
        Ok(())
    }

    fn authorized(&self, project_id: &str, id: &str, version: u32) -> Result<&Package, Diagnostic> {
        let p = self.get(id, version)?;
        if self.selected.get(&(project_id.into(), id.into())) != Some(&version) {
            return Err(Diagnostic::new("DENIED", id));
        }
        Ok(p)
    }

    pub fn disable(&mut self, project_id: &str, id: &str, version: u32) -> Result<(), Diagnostic> {
        self.authorized(project_id, id, version)?;
        self.selected.remove(&(project_id.into(), id.into()));
        Ok(())
    }

    /// Reinstalling the same version must not revive an old grant. Previously
    /// copied ONM definitions are independent data, not live registry links.
    pub fn remove(&mut self, id: &str, version: u32, allow: bool) -> Result<(), Diagnostic> {
        if !allow {
            return Err(Diagnostic::new("DENIED", id));
        }
        self.packages
            .remove(&(id.into(), version))
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", id))?;
        self.selected
            .retain(|(_, name), v| name != id || *v != version);
        Ok(())
    }

    /// Construct a new, validated project. The caller must separately opt in
    /// to running it. A failure never changes the host or the selected version.
    pub fn instantiate(
        &self,
        project_id: &str,
        id: &str,
        version: u32,
        base: &Project,
        args: &[Value],
    ) -> Result<Project, Diagnostic> {
        let package = self.authorized(project_id, id, version)?;
        let sig = package.signature()?;
        if args.len() != sig.inputs.len() {
            return Err(Diagnostic::new("ARITY", id));
        }
        for (index, (arg, expected)) in args.iter().zip(sig.inputs).enumerate() {
            if arg.ty() != expected {
                return Err(Diagnostic::new("TYPE", &format!("arg{index}")));
            }
            if matches!(arg,Value::Number(x) if !x.is_finite())
                || matches!(arg,Value::Array(a) if a.iter().any(|x|!x.is_finite()))
            {
                return Err(Diagnostic::new("NON_FINITE", &format!("arg{index}")));
            }
        }
        // Check the host first so a missing reference cannot silently bind to
        // one of the newly added definitions or generated argument nodes.
        validate_project(base)?;
        let mut project = base.clone();
        project.schema_version = 2;
        let index = install(package, &mut project)?;
        let entry = &project.subgraphs[index];
        let nodes = &mut project.graph.nodes;
        let mut used: BTreeSet<_> = nodes.iter().map(|n| n.id.clone()).collect();
        let mut append = |stem: &str, op: Op, inputs: Vec<String>| {
            let mut id = stem.to_owned();
            let mut suffix = 2;
            while !used.insert(id.clone()) {
                id = format!("{stem}_{suffix}");
                suffix += 1;
            }
            nodes.push(node(&id, op, inputs));
            id
        };
        let inputs = args
            .iter()
            .enumerate()
            .map(|(i, arg)| append(&format!("arg{i}"), Op::Constant(arg.clone()), vec![]))
            .collect();
        let call = append("call", Op::Call(entry.key()), inputs);
        append("result", Op::Display, vec![call.clone()]);
        for (i, export) in entry.exports.iter().enumerate() {
            let i = i + 1;
            let port = append(
                &format!("port{i}"),
                Op::Port { id: export.clone() },
                vec![call.clone()],
            );
            append(&format!("result{i}"), Op::Display, vec![port]);
        }
        validate_project(&project)?;
        Ok(project)
    }
}

// The package ID grammar excludes '@'. Keep the local graph version intact.
// A canonical save may reorder nodes, so compare by ID rather than array offset.
fn install(package: &Package, project: &mut Project) -> Result<usize, Diagnostic> {
    let prefix = format!("sdk:{}@{}:", package.id, package.version);
    let mut indices: BTreeMap<_, _> = project
        .subgraphs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.key(), i))
        .collect();
    for mut def in package.project.subgraphs.iter().cloned() {
        qualify(&mut def, &prefix);
        let key = def.key();
        if let Some(&i) = indices.get(&key) {
            let mut existing = project.subgraphs[i].clone();
            existing.graph.nodes.sort_by(|a, b| a.id.cmp(&b.id));
            def.graph.nodes.sort_by(|a, b| a.id.cmp(&b.id));
            // PartialEq alone equates -0.0 with 0.0. Retain the sign of
            // zero in constants, arrays, case values and parameter defaults.
            let encode =
                |d: &Subgraph| serde_json::to_vec(d).map_err(|_| Diagnostic::new("JSON", &key.id));
            if existing != def || encode(&existing)? != encode(&def)? {
                return Err(Diagnostic::new("CONFLICT", &key.id));
            }
        } else {
            indices.insert(key, project.subgraphs.len());
            project.subgraphs.push(def);
        }
    }
    let mut entry = package.entry.clone();
    entry.id.insert_str(0, &prefix);
    indices
        .get(&entry)
        .copied()
        .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &entry.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "com.example.meter";
    fn empty() -> Project {
        Project::read(br#"{"schema_version":1,"graph":{"nodes":[]}}"#).unwrap()
    }
    fn meter(version: u32) -> Package {
        let mut p = Project::read(include_bytes!("../../../examples/phase25/warmup.onm")).unwrap();
        let entry = p.subgraphs.iter_mut().find(|d| d.id == "heat").unwrap();
        entry.exports = vec!["target".into(), "start".into()];
        let key = entry.key();
        crate::pack(&p, &key, ID, version, "昇温", "Heating").unwrap()
    }

    #[test]
    fn grants_are_scoped_and_reinstall_does_not_revive_them() {
        let mut registry = Registry::default();
        assert_eq!(
            registry.register(meter(1), false).unwrap_err().code,
            "DENIED"
        );
        assert!(registry.enable("A", ID, 1, true).is_err());
        registry.register(meter(1), true).unwrap();
        assert!(registry.register(meter(1), true).is_err());
        registry.register(meter(2), true).unwrap();
        assert!(registry.authorized("A", ID, 1).is_err());
        assert!(registry.enable("A", ID, 1, false).is_err());
        registry.enable("A", ID, 1, true).unwrap();
        registry.enable("B", ID, 2, true).unwrap();
        assert!(registry.enable("A", ID, 3, true).is_err());
        assert!(registry.authorized("A", ID, 1).is_ok());
        assert!(registry.authorized("B", ID, 2).is_ok());
        assert!(registry.authorized("C", ID, 1).is_err());
        assert!(registry.authorized("A", ID, 2).is_err());
        registry.enable("A", ID, 2, true).unwrap();
        assert!(registry.authorized("A", ID, 1).is_err());
        assert!(registry.disable("A", ID, 1).is_err());
        registry.disable("A", ID, 2).unwrap();
        assert!(registry.authorized("A", ID, 2).is_err());
        assert!(registry.remove(ID, 2, false).is_err());
        assert!(registry.authorized("B", ID, 2).is_ok());
        registry.remove(ID, 2, true).unwrap();
        registry.register(meter(2), true).unwrap();
        assert!(registry.authorized("B", ID, 2).is_err());
    }

    #[test]
    fn invocation_reuses_exact_dependencies_after_canonical_save() {
        let mut registry = Registry::default();
        registry.register(meter(1), true).unwrap();
        registry.enable("A", ID, 1, true).unwrap();
        let install = |p: &Project, x| registry.instantiate("A", ID, 1, p, &[Value::Number(x)]);
        let first = install(&empty(), 20.0).unwrap();
        let saved = Project::read(&first.to_v2_bytes().unwrap()).unwrap();
        let second = install(&saved, 24.0).unwrap();
        assert_eq!(second.subgraphs.len(), 3);
        assert!(
            second
                .subgraphs
                .iter()
                .all(|d| d.id.starts_with("sdk:com.example.meter@1:"))
        );
        let outputs = onm_engine::run_project(&second, 1).unwrap().outputs;
        assert_eq!(outputs["result"], Value::Number(27.5));
        assert_eq!(outputs["result1"], Value::Number(28.0));
        assert_eq!(outputs["result2"], Value::Number(20.0));
        assert_eq!(outputs["result2_2"], Value::Number(24.0));
        let mut conflict = saved;
        conflict.subgraphs[0].graph.nodes[0].label = "changed".into();
        let before = conflict.clone();
        assert_eq!(install(&conflict, 5.0).unwrap_err().code, "CONFLICT");
        assert_eq!(conflict, before);
    }

    #[test]
    fn exact_argument_checks_and_no_implicit_execution() {
        let mut registry = Registry::default();
        let mut p = meter(1);
        let heat = p
            .project
            .subgraphs
            .iter_mut()
            .find(|d| d.id == "heat")
            .unwrap();
        for n in &mut heat.graph.nodes {
            match &mut n.op {
                Op::Param { default, .. } => *default = Some(Value::Number(20.0)),
                Op::WhileLoop { max_iterations, .. } => *max_iterations = 1,
                _ => (),
            }
        }
        registry.register(p, true).unwrap();
        registry.enable("A", ID, 1, true).unwrap();
        let install = |args: &[Value]| registry.instantiate("A", ID, 1, &empty(), args);
        assert_eq!(install(&[]).unwrap_err().code, "ARITY");
        assert_eq!(install(&[Value::Bool(true)]).unwrap_err().code, "TYPE");
        assert_eq!(
            install(&[Value::Number(f64::INFINITY)]).unwrap_err().code,
            "NON_FINITE"
        );
        let wired = install(&[Value::Number(20.0)]).unwrap();
        assert_eq!(
            onm_engine::run_project(&wired, 1).unwrap_err().code,
            "ITERATION_LIMIT"
        );
    }

    #[test]
    fn qualify_rewrites_branch_targets_only_and_preserves_text_keys() {
        let target = |id: &str, version| GraphRef {
            id: id.into(),
            version,
        };
        let mut def = Subgraph {
            id: "entry".into(),
            version: 1,
            graph: onm_core::Graph {
                nodes: vec![
                    node(
                        "bool",
                        Op::Branch {
                            when_true: target("yes", 1),
                            when_false: target("no", 2),
                        },
                        vec!["condition".into()],
                    ),
                    node(
                        "text",
                        Op::TextBranch {
                            arms: BTreeMap::from([
                                ("開始".into(), target("run", 3)),
                                ("Start".into(), target("run", 4)),
                            ]),
                            default: target("stop", 5),
                        },
                        vec!["key".into()],
                    ),
                ],
            },
            output: "text".into(),
            exports: vec![],
            stop: None,
        };
        qualify(&mut def, "lib:");
        let nodes = &def.graph.nodes;
        assert_eq!(nodes[0].inputs, ["condition"]);
        assert_eq!(nodes[1].inputs, ["key"]);
        assert_eq!(
            nodes[0].op,
            Op::Branch {
                when_true: target("lib:yes", 1),
                when_false: target("lib:no", 2),
            }
        );
        assert_eq!(
            nodes[1].op,
            Op::TextBranch {
                arms: BTreeMap::from([
                    ("開始".into(), target("lib:run", 3)),
                    ("Start".into(), target("lib:run", 4))
                ]),
                default: target("lib:stop", 5),
            }
        );
    }

    #[test]
    fn graph_references_are_qualified_but_wires_and_versions_are_local() {
        // Exercise each reference form including cleanup and an additional output.
        let target = GraphRef {
            id: "same".into(),
            version: 7,
        };
        let mut def = Subgraph {
            id: "wrapper".into(),
            version: 2,
            graph: onm_core::Graph {
                nodes: vec![
                    node("c", Op::Call(target.clone()), vec![]),
                    node(
                        "f",
                        Op::ForLoop {
                            body: target.clone(),
                            early_exit: false,
                        },
                        vec![],
                    ),
                    node(
                        "w",
                        Op::WhileLoop {
                            body: target.clone(),
                            max_iterations: 4,
                        },
                        vec![],
                    ),
                    node(
                        "s",
                        Op::Sequence {
                            steps: vec![target.clone(), target.clone()],
                            cleanup: Some(target),
                        },
                        vec![],
                    ),
                    node("p", Op::Port { id: "same".into() }, vec!["c".into()]),
                ],
            },
            output: "c".into(),
            exports: vec!["p".into()],
            stop: None,
        };
        qualify(&mut def, "test:");
        assert_eq!(def.id, "test:wrapper");
        assert_eq!(def.version, 2);
        let expected = GraphRef {
            id: "test:same".into(),
            version: 7,
        };
        let nodes = &def.graph.nodes;
        assert_eq!(nodes[0].op, Op::Call(expected.clone()));
        assert_eq!(
            nodes[1].op,
            Op::ForLoop {
                body: expected.clone(),
                early_exit: false
            }
        );
        assert_eq!(
            nodes[2].op,
            Op::WhileLoop {
                body: expected.clone(),
                max_iterations: 4
            }
        );
        assert_eq!(
            nodes[3].op,
            Op::Sequence {
                steps: vec![expected.clone(), expected.clone()],
                cleanup: Some(expected)
            }
        );
        assert_eq!(nodes[4].inputs, ["c"]);
        assert_eq!(nodes[4].op, Op::Port { id: "same".into() });
    }
}
