use super::Registry;
use crate::{Package, Signature};
use onm_core::{Diagnostic, GraphRef, Value};
use onm_engine::{CallResult, invoke_subgraph};

impl Registry {
    /// Call the public entry of one registered package version, never a private
    /// definition selected by the caller. Execution consent is per request and
    /// grants no device access. Signature output order includes every export.
    pub fn invoke(
        &self,
        project_id: &str,
        package: &GraphRef,
        expected: &Signature,
        args: &[Value],
        execute: bool,
        call_id: u64,
    ) -> Result<CallResult, Diagnostic> {
        self.invoke_checked(project_id, package, expected, execute, |resolved| {
            invoke_subgraph(
                &resolved.project.subgraphs,
                &resolved.entry,
                args,
                call_id,
                1,
            )
        })
    }

    fn invoke_checked(
        &self,
        project_id: &str,
        package: &GraphRef,
        expected: &Signature,
        execute: bool,
        run: impl FnOnce(&Package) -> Result<CallResult, Diagnostic>,
    ) -> Result<CallResult, Diagnostic> {
        if !execute {
            return Err(Diagnostic::new("DENIED", &package.id));
        }
        let resolved = self.authorized(project_id, &package.id, package.version)?;
        if resolved.signature()? != *expected {
            return Err(Diagnostic::new("TYPE", &package.id));
        }
        run(resolved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use onm_core::{Kind, Scalar, Type};
    use std::cell::Cell;

    fn double() -> Package {
        Package::read(
            br#"{
            "sdk":1,"id":"double","version":3,"ja":"2x","en":"Double",
            "permissions":["pure"],"entry":{"id":"multiply","version":7},
            "project":{"schema_version":2,"layout":{},"graph":{"nodes":[]},
              "subgraphs":[{"id":"multiply","version":7,"output":"twice","exports":["x"],
                "graph":{"nodes":[
                  {"id":"x","op":{"param":{"index":0,"ty":{"scalar":"i32"},
                    "default":{"dtype":"i32","value":"1"}}}},
                  {"id":"twice","op":"add","inputs":["x","x"]}
                ]}}]}
        }"#,
        )
        .unwrap()
    }

    fn int(n: i32) -> Value {
        Value::Typed(Scalar {
            dtype: Kind::I32,
            value: n.to_string(),
        })
    }

    #[test]
    fn signature_or_permission_mismatch_never_dispatches() {
        let package = double();
        let signature = package.signature().unwrap();
        let key = GraphRef {
            id: package.id.clone(),
            version: package.version,
        };
        let mut registry = Registry::default();
        registry.register(package, true).unwrap();
        registry.enable("host", &key.id, key.version, true).unwrap();

        let count = Cell::new(0);
        let run = |p: &Package| {
            count.set(count.get() + 1);
            invoke_subgraph(&p.project.subgraphs, &p.entry, &[int(3)], 42, 1)
        };
        let result = registry
            .invoke_checked("host", &key, &signature, true, run)
            .unwrap();
        assert_eq!(result.output, int(6));
        assert_eq!(result.exports["x"], int(3));
        assert_eq!(result.call_id, 42);
        for index in [0, 1] {
            let mut wrong = signature.clone();
            wrong.outputs[index] = Type::Text;
            assert_eq!(
                registry
                    .invoke_checked("host", &key, &wrong, true, run)
                    .unwrap_err()
                    .code,
                "TYPE"
            );
        }
        assert_eq!(
            registry
                .invoke_checked("host", &key, &signature, false, run)
                .unwrap_err()
                .code,
            "DENIED"
        );
        assert_eq!(
            registry
                .invoke_checked("other", &key, &signature, true, run)
                .unwrap_err()
                .code,
            "DENIED"
        );
        registry.remove(&key.id, key.version, true).unwrap();
        assert_eq!(
            registry
                .invoke_checked("host", &key, &signature, true, run)
                .unwrap_err()
                .code,
            "UNKNOWN_GRAPH"
        );
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn dynamic_calls_preserve_defaults_and_check_supplied_values() {
        let package = double();
        let signature = package.signature().unwrap();
        let key = GraphRef {
            id: package.id.clone(),
            version: package.version,
        };
        let mut registry = Registry::default();
        registry.register(package, true).unwrap();
        registry.enable("host", &key.id, key.version, true).unwrap();
        let invoke = |args: &[Value]| registry.invoke("host", &key, &signature, args, true, 9);
        assert_eq!(invoke(&[]).unwrap().output, int(2));
        assert_eq!(invoke(&[int(3)]).unwrap().output, int(6));
        assert_eq!(invoke(&[Value::Number(3.0)]).unwrap_err().code, "TYPE");
        assert_eq!(invoke(&[int(3), int(3)]).unwrap_err().code, "ARITY");
    }
}
