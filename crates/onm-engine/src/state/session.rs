//! A stateful invocation keeps state outside the immutable .onm graph.
use super::{Handle, Result, Scope, Snapshot, StateRun, validate};
use crate::{MAX_JOBS, Runtime};
use onm_core::{Diagnostic, Graph, GraphRef, Op, Subgraph, TypedProgram, Value, plan_all_typed};

use std::collections::BTreeMap;

/// Values from the same successful transition, including the declared public ports.
#[derive(Debug, PartialEq)]
pub struct Transition {
    pub state: Snapshot,
    pub exports: BTreeMap<String, Value>,
}

/// One run of a validated subgraph library. The first input and primary
/// result of each transition must both have the type of the initial value.
pub struct StateSession<'a> {
    defs: &'a [Subgraph],
    program: TypedProgram,
    jobs: usize,
    run: StateRun,
    types: BTreeMap<GraphRef, onm_core::Type>,
}

fn scope(graph: &GraphRef, instance: &str) -> Scope {
    Scope::Instance {
        graph: graph.clone(),
        instance: instance.into(),
    }
}

impl<'a> StateSession<'a> {
    pub fn new(defs: &'a [Subgraph], jobs: usize) -> Result<Self> {
        if !(1..=MAX_JOBS).contains(&jobs) {
            return Err(Diagnostic::new("JOBS", ""));
        }
        let program = plan_all_typed(&Graph { nodes: vec![] }, defs)?;
        Ok(Self {
            defs,
            program,
            jobs,
            run: StateRun::default(),
            types: BTreeMap::new(),
        })
    }

    fn definition(&self, graph: &GraphRef) -> Result<&Subgraph> {
        self.defs
            .iter()
            .find(|d| d.id == graph.id && d.version == graph.version)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &graph.id))
    }

    pub fn define(
        &mut self,
        graph: &GraphRef,
        instance: &str,
        initial: Value,
        depth: usize,
    ) -> Result<()> {
        let ty = initial.ty();
        if let Some(expected) = self.types.get(graph) {
            if ty != *expected {
                return Err(Diagnostic::new("TYPE", &graph.id));
            }
        } else {
            let def = self.definition(graph)?;
            let input = def
                .graph
                .nodes
                .iter()
                .find_map(|n| match n.op {
                    Op::Param { index: 0, ty, .. } => Some(ty),
                    _ => None,
                })
                .ok_or_else(|| Diagnostic::new("PARAM", &graph.id))?;
            if input != ty || self.program.bodies[graph].result != Some(ty) {
                return Err(Diagnostic::new("TYPE", &graph.id));
            }
            self.types.insert(graph.clone(), ty);
        }
        self.run
            .define(scope(graph, instance), instance, ty, initial, depth)
    }

    fn handle(&self, graph: &GraphRef, instance: &str) -> Result<Handle<'_>> {
        self.run.bind(&scope(graph, instance), instance)
    }

    /// read/reset take no arguments. set replaces the value. apply passes
    /// the locked state followed by args to the normal subgraph evaluator.
    pub fn invoke(
        &self,
        graph: &GraphRef,
        instance: &str,
        op: &str,
        args: &[Value],
    ) -> Result<Snapshot> {
        Ok(self.invoke_with_ports(graph, instance, op, args)?.state)
    }

    pub fn invoke_with_ports(
        &self,
        graph: &GraphRef,
        instance: &str,
        op: &str,
        args: &[Value],
    ) -> Result<Transition> {
        let h = self.handle(graph, instance)?;
        let mut exports = BTreeMap::new();
        let state = match (op, args) {
            ("read", []) => h.read(),
            ("reset", []) => h.reset(),
            ("set", [v]) => h.update(|_| Ok(v.clone())),
            ("apply", _) => {
                let def = self.definition(graph)?;
                let mut count = 0;
                for node in &def.graph.nodes {
                    if let Op::Param { index, ty, default } = &node.op {
                        count += 1;
                        if *index == 0 {
                            continue;
                        }
                        match args.get(index - 1) {
                            Some(value) => validate(*ty, value, &node.id)?,
                            None if default.is_some() => {}
                            None => return Err(Diagnostic::new("ARITY", &node.id)),
                        }
                    }
                }
                if args.len() >= count {
                    return Err(Diagnostic::new("ARITY", instance));
                }
                h.update(|state| {
                    let inputs: Vec<_> = std::iter::once(state).chain(args).collect();
                    let mut rt = Runtime::new(self.defs, &self.program, self.jobs, None);
                    let result = rt.call(graph, &inputs, instance)?;
                    exports = result.exports;
                    Ok(result.output)
                })
            }
            ("read" | "reset" | "set", _) => Err(Diagnostic::new("ARITY", instance)),
            _ => Err(Diagnostic::new("STATE_OPERATION", instance)),
        }?;
        Ok(Transition { state, exports })
    }

    /// Commit one new sample and return the state immediately before it.
    pub fn feedback(&self, graph: &GraphRef, instance: &str, next: Value) -> Result<Snapshot> {
        self.handle(graph, instance)?.feedback(next)
    }

    pub fn delayed(
        &self,
        graph: &GraphRef,
        instance: &str,
        delay: usize,
    ) -> Result<Option<Snapshot>> {
        self.handle(graph, instance)?.delayed(delay)
    }
    pub fn retire(&self, graph: &GraphRef, instance: &str) -> Result<()> {
        self.handle(graph, instance)?.retire()
    }
}
