//! Explicit recursion over validated, acyclic role graphs. Only target edges
//! are recursive. Ordinary calls and saved v2 graphs retain their cycle checks.
use onm_core::{Diagnostic, GraphRef, Op, Subgraph, Type, library_types};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecursiveDef {
    pub key: GraphRef,
    /// A -> bool. True selects the base case.
    pub guard: GraphRef,
    /// A -> T.
    pub base: GraphRef,
    /// A -> child arguments, in primary then declared export order.
    pub descend: GraphRef,
    /// Recursive definition in this batch or already registered.
    pub target: GraphRef,
    /// (A, child result) -> T.
    pub combine: GraphRef,
}

#[derive(Debug)]
struct Role {
    index: usize,
    inputs: Vec<Type>,
    outputs: Vec<Type>,
}

#[derive(Debug)]
pub struct RecursiveLibrary {
    defs: Vec<Subgraph>,
    roles: BTreeMap<GraphRef, Role>,
    entries: BTreeMap<GraphRef, RecursiveDef>,
}

impl RecursiveLibrary {
    /// Validate the complete role library before accepting recursive entries.
    pub fn new(defs: Vec<Subgraph>) -> Result<Self, Diagnostic> {
        let ports = library_types(&defs)?;
        let mut roles = BTreeMap::new();
        for (index, def) in defs.iter().enumerate() {
            let key = def.key();
            let mut params: Vec<_> = def
                .graph
                .nodes
                .iter()
                .filter_map(|node| match &node.op {
                    Op::Param { index, ty, .. } => Some((*index, *ty)),
                    _ => None,
                })
                .collect();
            params.sort_unstable_by_key(|p| p.0);
            let inputs = params.into_iter().map(|(_, ty)| ty).collect();
            let types = &ports[&key];
            let outputs = std::iter::once(&def.output)
                .chain(&def.exports)
                .map(|id| types[id])
                .collect();
            roles.insert(
                key,
                Role {
                    index,
                    inputs,
                    outputs,
                },
            );
        }
        Ok(Self {
            defs,
            roles,
            entries: BTreeMap::new(),
        })
    }

    /// Resolve every reference against the complete batch, then commit once.
    /// The recursive interface uses all positional inputs, even if ordinary
    /// calls to a role could omit some of them via defaults.
    pub fn register(&mut self, batch: Vec<RecursiveDef>) -> Result<(), Diagnostic> {
        let mut staged = BTreeMap::new();
        for entry in batch {
            let key = entry.key.clone();
            if key.id.trim().is_empty() {
                return Err(Diagnostic::new("EMPTY_ID", &key.id));
            }
            if self.roles.contains_key(&key)
                || self.entries.contains_key(&key)
                || staged.insert(key.clone(), entry).is_some()
            {
                return Err(Diagnostic::new("DUPLICATE_GRAPH", &key.id));
            }
        }

        let role = |key: &GraphRef| {
            self.roles
                .get(key)
                .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))
        };
        for entry in staged.values() {
            let child = staged
                .get(&entry.target)
                .or_else(|| self.entries.get(&entry.target))
                .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &entry.target.id))?;
            let guard = role(&entry.guard)?;
            let base = role(&entry.base)?;
            let descend = role(&entry.descend)?;
            let combine = role(&entry.combine)?;
            let child_base = role(&child.base)?;
            let error = |code| Diagnostic::new(code, &entry.key.id);
            if [guard, base, combine].iter().any(|r| r.outputs.len() != 1) {
                return Err(error("OUTPUT"));
            }
            let n = base.inputs.len();
            if guard.inputs.len() != n
                || descend.inputs.len() != n
                || descend.outputs.len() != child_base.inputs.len()
                || combine.inputs.len() != n + 1
            {
                return Err(error("ARITY"));
            }
            if guard.inputs != base.inputs
                || guard.outputs != [Type::Bool]
                || descend.inputs != base.inputs
                || descend.outputs != child_base.inputs
                || combine.inputs[..n] != base.inputs
                || combine.inputs[n] != child_base.outputs[0]
                || combine.outputs != base.outputs
            {
                return Err(error("TYPE"));
            }
        }
        self.entries.append(&mut staged);
        Ok(())
    }
}

use super::{Runtime, invoke::argument_types};
use onm_core::{Value, plan_invocation};

// Keep the language call stack off the native thread stack. Drain in reverse
// even when a guard, descent or combination exits early with a diagnostic.
#[derive(Default)]
struct Frames<'a>(Vec<(&'a RecursiveDef, Vec<Value>)>);
impl Drop for Frames<'_> {
    fn drop(&mut self) {
        while self.0.pop().is_some() {}
    }
}

impl RecursiveLibrary {
    /// Count the initial invocation as one. All roles share a single run budget.
    pub fn invoke(
        &self,
        key: &GraphRef,
        args: Vec<Value>,
        limit: u32,
    ) -> Result<Value, Diagnostic> {
        if limit == 0 {
            return Err(Diagnostic::new("ARGUMENT", "limit"));
        }
        let mut entry = self
            .entries
            .get(key)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))?;
        let types = argument_types(&args, key, &key.id)?;
        if types.len() != self.roles[&entry.guard].inputs.len() {
            return Err(Diagnostic::new("ARITY", &key.id));
        }
        let program = plan_invocation(&self.defs, &entry.guard, &types, &key.id)?;
        let mut rt = Runtime::new(&self.defs, &program, 1, None);
        let mut frames = Frames::default();
        // Drop active arguments before suspended parents, including on error.
        let mut args = args;
        let mut result = loop {
            let depth = frames.0.len() + 1;
            let site = format!("recursive[{depth}]");
            let refs: Vec<_> = args.iter().collect();
            match rt.call(&entry.guard, &refs, &site)?.output {
                Value::Bool(true) => break rt.call(&entry.base, &refs, &site)?.output,
                Value::Bool(false) => {}
                _ => return Err(Diagnostic::new("TYPE", &entry.guard.id)),
            }
            if depth >= limit as usize {
                return Err(Diagnostic::new(
                    "DEPTH",
                    &format!("{site}/{}", entry.target.id),
                ));
            }
            rt.reserve(
                std::mem::size_of_val(args.as_slice()) + size_of::<(&RecursiveDef, Vec<Value>)>(),
                &site,
            )?;
            let mut next = rt.call(&entry.descend, &refs, &site)?;
            let def = &self.defs[self.roles[&entry.descend].index];
            frames.0.push((entry, args));
            args = Vec::with_capacity(1 + def.exports.len());
            args.push(next.output);
            for id in &def.exports {
                args.push(
                    next.exports
                        .remove(id)
                        .ok_or_else(|| Diagnostic::new("OUTPUT", id))?,
                );
            }
            entry = &self.entries[&entry.target];
        };
        drop(args);
        while let Some((parent, values)) = frames.0.pop() {
            let site = format!("recursive[{}]", frames.0.len() + 1);
            let refs: Vec<_> = values.iter().chain(std::iter::once(&result)).collect();
            result = rt.call(&parent.combine, &refs, &site)?.output;
        }
        Ok(result)
    }
}
