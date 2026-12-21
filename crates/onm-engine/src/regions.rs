use super::{Diagnostic, GraphRef, Runtime, Value, size};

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
        let (def, plan) = self.bodies[key];
        let path = format!("{site}/{}@{}/", key.id, key.version);
        if let Some(debug) = &mut self.debug {
            debug.depth += 1;
        }
        let result = self.frame(&def.graph, plan, args, &path, Some(key));
        // Restore the caller's depth on error too: a failed step may be
        // followed by a sibling cleanup invocation.
        if let Some(debug) = &mut self.debug {
            debug.depth -= 1;
        }
        let mut locals = result?;
        let stop = def
            .stop
            .as_ref()
            .is_some_and(|id| matches!(locals[id.as_str()], Value::Bool(true)));
        let result = locals
            .remove(def.output.as_str())
            .expect("validated output");
        let exports = def
            .exports
            .iter()
            .map(|id| {
                (
                    id.clone(),
                    locals.remove(id.as_str()).expect("validated port"),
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
        post_test: bool,
        mut history: Option<&mut Vec<f64>>,
        site: &str,
    ) -> Result<Value, Diagnostic> {
        self.reserve(size(args[0]), site)?;
        if history.is_some() {
            self.reserve(count as usize * 8, site)?;
        }
        let mut state = args[0].clone();
        for i in 0..count {
            let index = Value::Number(f64::from(i));
            let mut inputs = vec![&state, &index];
            inputs.extend_from_slice(&args[1..]);
            let Returned {
                output: next, stop, ..
            } = self.call(body, &inputs, &format!("{site}[{i}]"))?;
            if let (Some(values), Value::Number(n)) = (&mut history, &next) {
                values.push(*n);
            }
            state = next;
            if post_test && stop {
                return Ok(state);
            }
        }
        if post_test {
            Err(Diagnostic::new("ITERATION_LIMIT", site))
        } else {
            Ok(state)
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
        let finish = cleanup
            .map(|key| self.call(key, &[input], &format!("{site}[cleanup]")))
            .transpose();
        if self.debug.as_ref().is_some_and(|debug| debug.aborted) {
            // The observer may also disconnect during cleanup itself.
            return finish.and(result);
        }
        // Nested cleanup can append its own related failures first. Insert
        // its primary before those, without duplicating a cleanup-only error.
        if let (Err(_), Err(error), Some(related)) = (&result, &finish, &mut self.related) {
            related.insert(before_cleanup, error.clone());
        }
        result.and_then(|value| finish.map(|_| value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use onm_core::{Project, validate_project};
    #[test]
    fn failed_step_skips_remaining_steps_but_runs_cleanup_once() {
        let source = include_str!("../../../examples/phase25/warmup.onm")
            .replace("\"max_iterations\": 12", "\"max_iterations\": 1");
        let p = Project::read(source.as_bytes()).unwrap();
        let program = validate_project(&p).unwrap();
        let bodies = p
            .subgraphs
            .iter()
            .map(|d| (d.key(), (d, &program.bodies[&d.key()])))
            .collect();
        let mut rt = Runtime {
            bodies,
            trace: vec![],
            bytes: super::super::BYTE_BUDGET,
            jobs: 1,
            debug: None,
            related: None,
        };
        let err = rt
            .frame(&p.graph, &program.main, &[], "", None)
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
