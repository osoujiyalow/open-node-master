use super::{Diagnostic, GraphRef, Runtime, Value, size};
use onm_core::{Op, Subgraph, Type};
use std::collections::BTreeMap;

// Only For extras (parameters 2 and above) are invariant. Keep the exact
// checked argument references, so a later iteration cannot accidentally
// apply the result of validation to a different input.
#[derive(Default)]
pub(super) struct IndexedInputs<'a>(BTreeMap<&'a str, &'a Value>);

impl<'a> IndexedInputs<'a> {
    pub(super) fn get(&self, id: &str) -> Option<&'a Value> {
        self.0.get(id).copied()
    }

    fn for_body(def: &'a Subgraph, args: &[&'a Value]) -> Self {
        let mut candidates = BTreeMap::new();
        for node in &def.graph.nodes {
            if let Op::Param {
                index,
                ty: Type::Array,
                ..
            } = node.op
            {
                // repeat receives [state, extra0, ...]. The iteration index
                // will be inserted at parameter 1 just before each call.
                if index < 2 {
                    continue;
                }
                if let Some(v @ Value::Array(_)) = args.get(index - 1).copied() {
                    candidates.insert(node.id.as_str(), (v, false));
                }
            }
        }
        if candidates.is_empty() {
            return Self::default();
        }
        candidates.remove(def.output.as_str());
        for id in def.exports.iter().chain(&def.stop) {
            candidates.remove(id.as_str());
        }
        for node in &def.graph.nodes {
            for (port, id) in node.inputs.iter().enumerate() {
                if port == 0 && matches!(node.op, Op::Index) {
                    if let Some((_, used)) = candidates.get_mut(id.as_str()) {
                        *used = true;
                    }
                } else {
                    candidates.remove(id.as_str());
                }
            }
        }
        // A single wire can feed multiple parameters. Cache by identity
        // only for this check, while all borrowed inputs remain alive.
        let mut checked = BTreeMap::new();
        let mut result = Self::default();
        for (id, (value, used)) in candidates {
            let Value::Array(a) = value else { continue };
            if used
                && *checked.entry(std::ptr::from_ref(value)).or_insert_with(|| {
                    a.len() <= super::eval::MAX_ARRAY_LEN && a.iter().all(|n| n.is_finite())
                })
            {
                result.0.insert(id, value);
            }
        }
        result
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LoopMode {
    For,
    ForWithStop,
    While,
}

// Collection buffers belong to one For invocation and are moved into
// their consumer nodes. Never retain the body's other outputs between steps.
#[derive(Default)]
pub(super) struct LoopOutputs<'a> {
    pub history: Option<Vec<f64>>,
    pub collectors: BTreeMap<&'a str, Collector<'a>>,
}

pub(super) struct Collector<'a> {
    pub value: Option<&'a str>,
    pub accept: &'a str,
    pub samples: Value,
}

impl Collector<'_> {
    // Samples are charged when accepted. Only the Boolean tensor also
    // needs a decimal extent, known once the For has finished.
    pub(super) fn shape_bytes(&self) -> usize {
        match &self.samples {
            Value::BoolTensor { values, .. } => {
                size_of::<String>() + 1 + values.len().checked_ilog10().unwrap_or(0) as usize
            }
            _ => 0,
        }
    }

    pub(super) fn finish(mut self) -> Value {
        if let Value::BoolTensor { shape, values } = &mut self.samples {
            *shape = vec![values.len().to_string()];
        }
        self.samples
    }
}

pub(super) struct Returned {
    pub output: Value,
    pub exports: std::collections::BTreeMap<String, Value>,
    stop: bool,
}

impl Runtime<'_, '_> {
    pub(super) fn call(
        &mut self,
        key: &GraphRef,
        args: &[&Value],
        site: &str,
    ) -> Result<Returned, Diagnostic> {
        self.call_inner(key, args, site, &IndexedInputs::default())
    }

    fn call_inner(
        &mut self,
        key: &GraphRef,
        args: &[&Value],
        site: &str,
        indexed: &IndexedInputs<'_>,
    ) -> Result<Returned, Diagnostic> {
        let (def, plan) = self.bodies[key];
        let path = format!("{site}/{}@{}/", key.id, key.version);
        if let Some(debug) = &mut self.debug {
            debug.depth += 1;
        }
        let result = self.frame(&def.graph, plan, args, &path, Some(key), indexed);
        // Restore the caller's depth on error too: a failed step may be
        // followed by a sibling cleanup invocation.
        if let Some(debug) = &mut self.debug {
            debug.finish_frame(result.as_ref().err());
            debug.depth -= 1;
        }
        let mut locals = result?;
        let stop = def
            .stop
            .as_ref()
            .is_some_and(|id| matches!(locals[id.as_str()].as_ref(), Value::Bool(true)));
        let result = locals
            .remove(def.output.as_str())
            .expect("validated output")
            .into_owned();
        let exports = def
            .exports
            .iter()
            .map(|id| {
                (
                    id.clone(),
                    locals
                        .remove(id.as_str())
                        .expect("validated port")
                        .into_owned(),
                )
            })
            .collect();
        Ok(Returned {
            output: result,
            stop,
            exports,
        })
    }

    pub(super) fn repeat(
        &mut self,
        body: &GraphRef,
        args: &[&Value],
        count: u32,
        mode: LoopMode,
        outputs: &mut LoopOutputs<'_>,
        site: &str,
    ) -> Result<(Value, u32), Diagnostic> {
        self.reserve(size(args[0]), site)?;
        if outputs.history.is_some() && mode != LoopMode::ForWithStop {
            self.reserve(count as usize * size_of::<f64>(), site)?;
        }
        let mut state = args[0].clone();
        let indexed = if mode != LoopMode::While
            && count != 0
            && args[1..].iter().any(|v| matches!(v, Value::Array(_)))
        {
            IndexedInputs::for_body(self.bodies[body].0, args)
        } else {
            IndexedInputs::default()
        };
        for i in 0..count {
            self.checkpoint(site)?;
            let index = Value::Number(f64::from(i));
            let mut inputs = vec![&state, &index];
            inputs.extend_from_slice(&args[1..]);
            let Returned {
                output: next,
                stop,
                exports,
            } = self.call_inner(body, &inputs, &format!("{site}[{i}]"), &indexed)?;
            if let (Some(values), Value::Number(n)) = (&mut outputs.history, &next) {
                // A stopping For may finish long before its upper bound.
                // Charge each committed sample, including the stopping one.
                if mode == LoopMode::ForWithStop {
                    self.reserve(size_of::<f64>(), site)?;
                }
                values.push(*n);
            }
            // Rejected samples still take work. Charge the entire fan-out
            // before traversal, sharing the node cap across nested frames.
            if outputs.collectors.len()
                > super::NODE_BUDGET - self.trace.len() - self.collection_steps
            {
                return Err(Diagnostic::new("LIMIT", site));
            }
            self.collection_steps += outputs.collectors.len();
            for collector in outputs.collectors.values_mut() {
                let Some(Value::Bool(accept)) = exports.get(collector.accept) else {
                    return Err(Diagnostic::new("COLLECT", site));
                };
                if *accept {
                    let selected = match collector.value {
                        Some(key) => exports
                            .get(key)
                            .ok_or_else(|| Diagnostic::new("COLLECT", site))?,
                        None => &next,
                    };
                    match (&mut collector.samples, selected) {
                        (Value::BoolTensor { values, .. }, Value::Bool(b)) => {
                            self.reserve(size_of::<bool>(), site)?;
                            values.push(*b);
                        }
                        (Value::Array(values), Value::Number(n)) => {
                            self.reserve(size_of::<f64>(), site)?;
                            values.push(*n);
                        }
                        (Value::Vector(v), Value::Typed(s)) if v.dtype == s.dtype => {
                            // Keep exact decimal spellings, including full-width
                            // integers and the sign of floating-point zero.
                            self.reserve(size_of::<String>() + s.value.len(), site)?;
                            v.values.push(s.value.clone());
                        }
                        _ => return Err(Diagnostic::new("TYPE", site)),
                    }
                }
            }
            self.checkpoint(site)?;
            state = next;
            // Commit both the sample and the state before honoring a stop.
            if mode != LoopMode::For && stop {
                return Ok((state, i + 1));
            }
        }
        if mode == LoopMode::While {
            Err(Diagnostic::new("ITERATION_LIMIT", site))
        } else {
            Ok((state, count))
        }
    }

    pub(super) fn sequence(
        &mut self,
        steps: &[GraphRef],
        cleanup: Option<&GraphRef>,
        input: &Value,
        site: &str,
    ) -> Result<Value, Diagnostic> {
        self.reserve(size(input), site)?;
        let result = steps
            .iter()
            .enumerate()
            .try_fold(input.clone(), |value, (i, key)| {
                self.call(key, &[&value], &format!("{site}[{i}]"))
                    .map(|r| r.output)
            });
        // If the debugger disconnected, do not start another node while
        // unwinding the current sequence or any enclosing sequence.
        if self.debug.as_ref().is_some_and(|debug| debug.aborted) {
            return result;
        }
        // Cleanup receives the original argument even when a step failed.
        // Keep the first failure if cleanup fails as well.
        let before_cleanup = self.related.as_ref().map_or(0, Vec::len);
        // Mask the entire cleanup subtree, not the shared flag. Restore the
        // enclosing mask even when a nested cleanup returns an error.
        let previous = self
            .control
            .as_mut()
            .map(|c| std::mem::replace(&mut c.cleaning, true));
        let finish = cleanup
            .map(|key| self.call(key, &[input], &format!("{site}[cleanup]")))
            .transpose();
        if let (Some(control), Some(previous)) = (&mut self.control, previous) {
            control.cleaning = previous;
        }
        if self.debug.as_ref().is_some_and(|debug| debug.aborted) {
            // The observer may also disconnect during cleanup itself.
            return finish.and(result);
        }
        let result = result.and_then(|output| self.checkpoint(site).map(|()| output));
        // Nested cleanup can append its own related failures first. Insert
        // its primary before those, without duplicating a cleanup-only error.
        if let (Err(_), Err(error), Some(related)) = (&result, &finish, &mut self.related) {
            related.insert(before_cleanup, error.clone());
        }
        let output = result?;
        finish?;
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use onm_core::{Project, validate_project_typed};
    #[test]
    fn only_private_index_only_parameters_borrow_the_exact_array() {
        let project =
            Project::read(include_bytes!("../../../examples/phase25/energy.onm")).unwrap();
        let def = &project.subgraphs[0];
        let state = Value::Number(1.0);
        let samples = Value::Array(vec![2.0, 4.0]);
        let args = [&state, &samples, &state];
        let selected = IndexedInputs::for_body(def, &args);
        assert!(std::ptr::eq(selected.get("samples").unwrap(), &samples));
        assert!(
            IndexedInputs::for_body(def, &[&state])
                .get("samples")
                .is_none()
        );
        for invalid in [
            Value::Array(vec![1.0, f64::NAN]),
            Value::Array(vec![0.; super::super::eval::MAX_ARRAY_LEN + 1]),
        ] {
            assert!(
                IndexedInputs::for_body(def, &[&state, &invalid, &state])
                    .get("samples")
                    .is_none()
            );
        }
        let mut changed = def.clone();
        changed.exports.push("samples".into());
        assert!(
            IndexedInputs::for_body(&changed, &args)
                .get("samples")
                .is_none()
        );
        changed.exports.clear();
        changed.output = "samples".into();
        assert!(
            IndexedInputs::for_body(&changed, &args)
                .get("samples")
                .is_none()
        );
        changed.output = def.output.clone();
        let mut other = def
            .graph
            .nodes
            .iter()
            .find(|n| n.id == "power")
            .unwrap()
            .clone();
        other.id = "also_sum".into();
        other.op = Op::Sum;
        other.inputs.truncate(1);
        changed.graph.nodes.push(other);
        assert!(
            IndexedInputs::for_body(&changed, &args)
                .get("samples")
                .is_none()
        );
    }

    #[test]
    fn failed_step_skips_remaining_steps_but_runs_cleanup_once() {
        let source = include_str!("../../../examples/phase25/warmup.onm")
            .replace("\"max_iterations\": 12", "\"max_iterations\": 1");
        let p = Project::read(source.as_bytes()).unwrap();
        let program = validate_project_typed(&p).unwrap();
        let bodies = p
            .subgraphs
            .iter()
            .map(|d| (d.key(), (d, &program.bodies[&d.key()])))
            .collect();
        let mut rt = Runtime {
            bodies,
            trace: vec![],
            collection_steps: 0,
            bytes: super::super::BYTE_BUDGET,
            jobs: 1,
            debug: None,
            control: None,
            related: None,
        };
        let err = rt
            .frame(
                &p.graph,
                &program.main,
                &[],
                "",
                None,
                &IndexedInputs::default(),
            )
            .unwrap_err();
        assert_eq!(err.code, "ITERATION_LIMIT");
        assert!(!rt.trace.iter().any(|m| m.id.contains("readout@")));
        let cleanup = p.subgraphs.iter().find(|d| d.id == "reset").unwrap();
        assert_eq!(
            rt.trace
                .iter()
                .filter(|m| m.id == format!("run[cleanup]/reset@1/{}", cleanup.output))
                .count(),
            1
        );
    }
}
