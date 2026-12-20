use super::{Diagnostic, GraphRef, Runtime, Value, size};

pub(super) struct Returned {
    pub output: Value,
    pub exports: std::collections::BTreeMap<String, Value>,
    stop: bool,
}

impl Runtime<'_> {
    pub(super) fn call(
        &mut self,
        key: &GraphRef,
        args: &[&Value],
        site: &str,
    ) -> Result<Returned, Diagnostic> {
        let (def, plan) = self.bodies[key];
        let path = format!("{site}/{}@{}/", key.id, key.version);
        let mut locals = self.frame(&def.graph, plan, args, &path)?;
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
        // Cleanup receives the original argument even when a step failed.
        // Keep the first failure if cleanup fails as well.
        let finish = cleanup
            .map(|key| self.call(key, &[input], &format!("{site}[cleanup]")))
            .transpose();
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
        };
        let err = rt.frame(&p.graph, &program.main, &[], "").unwrap_err();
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
