//! Structured failures keep occurrence IDs separate from localized messages.
//! No changes to the wire format or to legacy `Diagnostic` callers.
use crate::{Diagnostic, GraphRef, Node, Project};
use std::collections::{BTreeMap, BTreeSet};

fn check(value: &str, node: &str) -> Result<(), Diagnostic> {
    if value.trim().is_empty() {
        return Err(Diagnostic::new("DIAGNOSTIC_EMPTY", node));
    }
    Ok(())
}

/// One occurrence. Repeated occurrences of the same error code can have
/// different IDs, while copies propagated along several wires share one ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    id: String,
    diagnostic: Diagnostic,
    cause: Option<String>,
    graph: Option<GraphRef>,
    port: Option<String>,
}

impl Failure {
    pub fn new(id: &str, diagnostic: Diagnostic, cause: Option<&str>) -> Result<Self, Diagnostic> {
        check(id, &diagnostic.node)?;
        check(diagnostic.code, &diagnostic.node)?;
        if let Some(cause) = cause {
            check(cause, &diagnostic.node)?;
        }
        Ok(Self {
            id: id.into(),
            diagnostic,
            cause: cause.map(String::from),
            graph: None,
            port: None,
        })
    }

    /// None selects the main graph. A named subgraph resolves only at the
    /// captured version, never a newer version reusing the same node ID.
    pub fn at(mut self, graph: Option<GraphRef>, port: Option<&str>) -> Result<Self, Diagnostic> {
        if let Some(graph) = &graph {
            check(&graph.id, &self.diagnostic.node)?;
        }
        if let Some(port) = port {
            check(port, &self.diagnostic.node)?;
        }
        self.graph = graph;
        self.port = port.map(String::from);
        Ok(self)
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn diagnostic(&self) -> &Diagnostic {
        &self.diagnostic
    }
    pub fn cause(&self) -> Option<&str> {
        self.cause.as_deref()
    }
    pub fn graph(&self) -> Option<&GraphRef> {
        self.graph.as_ref()
    }
    pub fn port(&self) -> Option<&str> {
        self.port.as_deref()
    }

    /// Navigation ignores labels and coordinates. On deletion the diagnostic
    /// still retains the original graph, node and port IDs for display.
    pub fn locate<'a>(&self, project: &'a Project) -> Option<&'a Node> {
        let graph = match &self.graph {
            None => &project.graph,
            Some(key) => {
                &project
                    .subgraphs
                    .iter()
                    .find(|g| g.id == key.id && g.version == key.version)?
                    .graph
            }
        };
        graph.nodes.iter().find(|n| n.id == self.diagnostic.node)
    }
}

/// Advisory metadata is separate from the failure channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    code: &'static str,
    node: String,
}

impl Warning {
    pub fn new(code: &'static str, node: &str) -> Result<Self, Diagnostic> {
        check(code, node)?;
        Ok(Self {
            code,
            node: node.into(),
        })
    }

    pub fn code(&self) -> &'static str {
        self.code
    }
    pub fn node(&self) -> &str {
        &self.node
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithWarnings<T> {
    pub value: T,
    pub warnings: Vec<Warning>,
}

/// An error cannot become a usable value simply by attaching warnings.
pub fn with_warnings<T>(
    result: Result<T, Diagnostic>,
    warnings: Vec<Warning>,
) -> Result<WithWarnings<T>, Diagnostic> {
    result.map(|value| WithWarnings { value, warnings })
}

#[derive(Debug, Default)]
pub struct Failures {
    ordered: Vec<Failure>,
    by_id: BTreeMap<String, usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Trace<'a> {
    pub chain: Vec<&'a Failure>,
    pub end: TraceEnd<'a>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TraceEnd<'a> {
    Root,
    Missing(&'a str),
    Cycle(&'a str),
}

impl Failures {
    /// Merge a sequence already in logical input order.
    pub fn merge(inputs: impl IntoIterator<Item = Failure>) -> Self {
        let mut failures = Self::default();
        for failure in inputs {
            failures.by_id.entry(failure.id.clone()).or_insert_with(|| {
                let index = failures.ordered.len();
                failures.ordered.push(failure);
                index
            });
        }
        failures
    }

    /// For parallel jobs, pass each worker's original input index. Sort
    /// before deduplication so a faster later wire cannot displace the first.
    pub fn merge_indexed(completions: impl IntoIterator<Item = (usize, Failure)>) -> Self {
        let mut ordered: Vec<_> = completions.into_iter().collect();
        ordered.sort_by_key(|(index, _)| *index);
        Self::merge(ordered.into_iter().map(|(_, failure)| failure))
    }

    pub fn primary(&self) -> Option<&Failure> {
        self.ordered.first()
    }

    pub fn related(&self) -> &[Failure] {
        self.ordered.get(1..).unwrap_or_default()
    }

    /// Iterative traversal handles untrusted depth without recursion.
    pub fn trace<'a>(&'a self, mut id: &'a str) -> Trace<'a> {
        let mut chain = Vec::new();
        let mut seen = BTreeSet::new();
        let end = loop {
            let Some(&index) = self.by_id.get(id) else {
                break TraceEnd::Missing(id);
            };
            if !seen.insert(index) {
                break TraceEnd::Cycle(id);
            }
            let failure = &self.ordered[index];
            chain.push(failure);
            let Some(next) = failure.cause() else {
                break TraceEnd::Root;
            };
            id = next;
        };
        Trace { chain, end }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Graph, Op, Subgraph, Value, i18n::Lang};

    fn failure(id: &str, cause: Option<&str>) -> Failure {
        Failure::new(id, Diagnostic::new("TYPE", "入力"), cause).unwrap()
    }

    #[test]
    fn stable_identity_and_required_category() {
        let a = failure("発生A", None);
        assert_ne!(
            Lang::Ja.message(a.diagnostic().code),
            Lang::En.message(a.diagnostic().code)
        );
        assert_eq!(a.id(), "発生A");
        for (id, code, cause) in [
            ("", "TYPE", None),
            ("A", "　", None),
            ("A", "TYPE", Some(" ")),
        ] {
            assert_eq!(
                Failure::new(id, Diagnostic::new(code, "入力"), cause)
                    .unwrap_err()
                    .code,
                "DIAGNOSTIC_EMPTY"
            );
        }
        assert!(a.at(None, Some(" ")).is_err());
        assert!(Warning::new("", "入力").is_err());
    }

    #[test]
    fn valid_values_pass_and_failures_stay_failed() {
        let warnings = vec![Warning::new("NEAR_LIMIT", "入力").unwrap()];
        let good = with_warnings(Ok(3), warnings.clone()).unwrap();
        assert_eq!(good.value + 1, 4);
        assert_eq!(good.warnings[0].node(), "入力");
        assert_eq!(good.warnings[0].code(), "NEAR_LIMIT");
        let error = Diagnostic::new("TYPE", "入力");
        assert_eq!(
            with_warnings::<i32>(Err(error.clone()), warnings),
            Err(error)
        );
    }

    #[test]
    fn merge_by_wire_order_deduplicates_before_reporting() {
        let first = failure("A", Some("B"));
        let second = failure("B", None);
        let failures = Failures::merge_indexed([
            (1, second.clone()),
            (2, failure("A", None)),
            (0, first.clone()),
        ]);
        assert_eq!(failures.primary(), Some(&first));
        assert_eq!(failures.related(), &[second]);
        assert!(Failures::default().primary().is_none());
        assert!(Failures::default().related().is_empty());
    }

    #[test]
    fn cause_chain_keeps_the_root_and_stops_before_repeating() {
        let a = failure("A", Some("B"));
        let b = failure("B", Some("機器"));
        let root = failure("機器", None);
        let complete = Failures::merge([a.clone(), b.clone(), root.clone()]);
        assert_eq!(
            complete.trace("A"),
            Trace {
                chain: vec![&a, &b, &root],
                end: TraceEnd::Root
            }
        );
        let cycle = failure("B", Some("A"));
        let cyclic = Failures::merge([a.clone(), cycle.clone()]);
        assert_eq!(
            cyclic.trace("A"),
            Trace {
                chain: vec![&a, &cycle],
                end: TraceEnd::Cycle("A")
            }
        );
        assert_eq!(
            Failures::merge([a.clone()]).trace("A"),
            Trace {
                chain: vec![&a],
                end: TraceEnd::Missing("B")
            }
        );
    }

    #[test]
    fn layout_and_deletion_do_not_retarget_a_versioned_location() {
        let graph = Graph {
            nodes: vec![Node {
                id: "入力".into(),
                label: "主".into(),
                op: Op::Constant(Value::Bool(true)),
                inputs: vec![],
                after: vec![],
            }],
        };
        let mut sub = Subgraph {
            id: "測定".into(),
            version: 2,
            graph: graph.clone(),
            output: "入力".into(),
            exports: vec![],
            stop: None,
        };
        sub.graph.nodes[0].label = "副".into();
        let key = sub.key();
        let mut project = Project {
            schema_version: 2,
            graph,
            subgraphs: vec![sub],
            layout: BTreeMap::new(),
        };
        let a = failure("A", None)
            .at(Some(key.clone()), Some("out"))
            .unwrap();
        assert_eq!(a.locate(&project).unwrap().label, "副");
        project
            .layout
            .insert("測定".into(), serde_json::json!({"入力":[50,10]}));
        assert_eq!(a.locate(&project).unwrap().label, "副");
        project.subgraphs[0].version += 1;
        assert!(a.locate(&project).is_none());
        project.subgraphs.clear();
        assert!(a.locate(&project).is_none());
        assert_eq!(a.graph(), Some(&key));
        assert_eq!(a.port(), Some("out"));
        assert_eq!(a.diagnostic().node, "入力");
    }
}
