//! Reentrant host calls. Each invocation owns its planner and runtime;
//! the caller's correlation ID is metadata, never a lookup into shared state.
use super::{BYTE_BUDGET, MAX_JOBS, NODE_BUDGET, Runtime, size};
use super::{Measurement, RunControl, RunFailure};
use onm_core::{Diagnostic, GraphRef, Subgraph, Value, plan_invocation};
use std::collections::BTreeMap;
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Debug, PartialEq)]
pub struct CallResult {
    pub call_id: u64,
    pub output: Value,
    pub exports: BTreeMap<String, Value>,
}

/// Invoke only the selected body. Supplied arguments must have the declared
/// types; trailing defaults and exports follow ordinary graph call rules.
/// The caller may serialize this operation through a shared SerialCalls.
pub fn invoke_subgraph(
    defs: &[Subgraph],
    key: &GraphRef,
    args: &[Value],
    call_id: u64,
    jobs: usize,
) -> Result<CallResult, Diagnostic> {
    invoke_inner(defs, key, args, call_id, jobs, None, None).map_err(|failure| failure.primary)
}

/// Bind by stable port ID before entering a new runtime frame. A supplied
/// value always takes precedence, including zero, false and empty strings.
/// Only omit ports with no wire. Propagate upstream errors before invoking.
pub fn invoke_named(
    defs: &[Subgraph],
    key: &GraphRef,
    ports: &[onm_core::PortDecl],
    bindings: &BTreeMap<String, Value>,
    call_id: u64,
    jobs: usize,
) -> Result<CallResult, Diagnostic> {
    // Check input payloads before materializing owned positional values.
    if bindings.len() > NODE_BUDGET {
        return Err(Diagnostic::new("LIMIT", &key.id));
    }
    bindings
        .values()
        .try_fold(BYTE_BUDGET, |remaining, value| {
            remaining
                .checked_sub(size(value))
                .ok_or_else(|| Diagnostic::new("LIMIT", &key.id))
        })?;
    let signature = onm_core::declare_ports(defs, key, ports)?;
    let args = signature.bind(bindings)?;
    invoke_subgraph(defs, key, &args, call_id, jobs)
}

/// Only absent keys may select a default. An attached producer failure
/// aborts the call before any part of the destination body can start.
pub fn invoke_connected(
    defs: &[Subgraph],
    key: &GraphRef,
    ports: &[onm_core::PortDecl],
    sources: BTreeMap<String, Result<Value, Diagnostic>>,
    call_id: u64,
    jobs: usize,
) -> Result<CallResult, Diagnostic> {
    let bindings = sources
        .into_iter()
        .map(|(id, result)| result.map(|v| (id, v)))
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    invoke_named(defs, key, ports, &bindings, call_id, jobs)
}

/// Run one isolated host call with cooperative cancellation. Use a fresh,
/// initially false flag per invocation and leave it set once stopped. Active
/// operations finish before cancellation is observed. Entered sequences
/// unwind with cleanup protected, and an error never exposes partial outputs.
pub fn invoke_subgraph_cancellable(
    defs: &[Subgraph],
    key: &GraphRef,
    args: &[Value],
    call_id: u64,
    jobs: usize,
    cancel: Arc<AtomicBool>,
    on_step: &mut dyn FnMut(&Measurement),
) -> Result<CallResult, RunFailure> {
    let control = RunControl {
        cancel,
        on_step,
        cleaning: false,
    };
    invoke_inner(defs, key, args, call_id, jobs, None, Some(control))
}

pub(super) fn argument_types(
    args: &[Value],
    key: &GraphRef,
    site: &str,
) -> Result<Vec<onm_core::Type>, Diagnostic> {
    // Reject oversized input before allocating the type and reference lists.
    // Actual copies remain charged by Param inside the isolated frame.
    let limit = || Diagnostic::new("LIMIT", site);
    if args.len() > NODE_BUDGET || key.id.len() > BYTE_BUDGET {
        return Err(limit());
    }
    let mut remaining = BYTE_BUDGET;
    let mut inputs = Vec::with_capacity(args.len());
    for (index, value) in args.iter().enumerate() {
        remaining = remaining.checked_sub(size(value)).ok_or_else(limit)?;
        let error = |code| Diagnostic::new(code, &format!("{site} input={index}"));
        match value {
            Value::Enum(_) => return Err(error("ENUM_TYPE")),
            Value::Number(x) if !x.is_finite() => return Err(error("NON_FINITE")),
            Value::Array(xs) if xs.iter().any(|x| !x.is_finite()) => {
                return Err(error("NON_FINITE"));
            }
            _ => value.check_typed().map_err(error)?,
        }
        inputs.push(value.ty());
    }
    Ok(inputs)
}

fn invoke_inner<'obs>(
    defs: &[Subgraph],
    key: &GraphRef,
    args: &[Value],
    call_id: u64,
    jobs: usize,
    debug: Option<super::Debugger<'obs>>,
    control: Option<RunControl<'obs>>,
) -> Result<CallResult, RunFailure> {
    if !(1..=MAX_JOBS).contains(&jobs) {
        return Err(Diagnostic::new("JOBS", "").into());
    }
    let site = format!("call_{call_id}");
    let inputs = argument_types(args, key, &site)?;
    let program = plan_invocation(defs, key, &inputs, &site)?;
    drop(inputs);
    let mut runtime = Runtime::new(defs, &program, jobs, debug);
    runtime.related = control.as_ref().map(|_| Vec::new());
    runtime.control = control;
    runtime.checkpoint(&site)?;
    let refs: Vec<_> = args.iter().collect();
    let result = runtime
        .call(key, &refs, &site)
        .map_err(|primary| RunFailure {
            primary,
            related: runtime.related.take().unwrap_or_default(),
        })?;
    runtime.checkpoint(&site)?;
    Ok(CallResult {
        call_id,
        output: result.output,
        exports: result.exports,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use onm_core::{Graph, Kind, Node, Op, Tensor, Type, Vector};
    fn node(id: String, op: Op, inputs: Vec<String>) -> Node {
        Node {
            id,
            op,
            inputs,
            after: vec![],
            label: String::new(),
        }
    }

    fn identity(ty: Type) -> Subgraph {
        Subgraph {
            id: "local".into(),
            version: 1,
            graph: Graph {
                nodes: vec![
                    node(
                        "slot".into(),
                        Op::Param {
                            index: 0,
                            ty,
                            default: None,
                        },
                        vec![],
                    ),
                    node("copy".into(), Op::Display, vec!["slot".into()]),
                ],
            },
            output: "slot".into(),
            exports: vec!["copy".into()],
            stop: None,
        }
    }

    #[test]
    fn b_finishes_while_a_is_paused_after_storing_its_argument() {
        let defs = [identity(Type::Number)];
        let key = defs[0].key();
        let mut seen = false;
        let mut observe = |event: crate::DebugEvent<'_>| {
            if event.node.id == "copy" && event.output.is_none() {
                assert_eq!(event.inputs, [&Value::Number(2.0)]);
                let b = invoke_subgraph(&defs, &key, &[Value::Number(9.0)], 42, 1)?;
                assert_eq!(b.call_id, 42);
                assert_eq!(b.exports["copy"], Value::Number(9.0));
                seen = true;
            }
            Ok(())
        };
        let debug = crate::Debugger {
            calls: None,
            frames: Vec::new(),
            observer: &mut observe,
            next_frame: 0,
            depth: 0,
            paused: std::time::Duration::ZERO,
            aborted: false,
        };
        let a = invoke_inner(&defs, &key, &[Value::Number(2.0)], 41, 1, Some(debug), None).unwrap();
        assert!(seen);
        assert_eq!(a.call_id, 41);
        assert_eq!(a.exports["copy"], Value::Number(2.0));
    }

    #[test]
    fn concurrent_ids_keep_separate_values_and_exports() {
        let defs = [identity(Type::Number)];
        let key = defs[0].key();
        std::thread::scope(|s| {
            let invoke = |id, x| invoke_subgraph(&defs, &key, &[Value::Number(x)], id, 1).unwrap();
            let first = s.spawn(move || invoke(1, 2.0));
            let second = invoke(2, 9.0);
            for (result, id, value) in [(second, 2, 9.0), (first.join().unwrap(), 1, 2.0)] {
                assert_eq!(result.call_id, id);
                assert_eq!(result.output, Value::Number(value));
                assert_eq!(result.exports["copy"], result.output);
            }
        });
    }

    #[test]
    fn preflight_checks_values_arguments_and_workers() {
        let defs = [identity(Type::Number)];
        let key = defs[0].key();
        let invoke = |args: &[Value], jobs| {
            invoke_subgraph(&defs, &key, args, 0, jobs)
                .unwrap_err()
                .code
        };
        assert_eq!(invoke(&[], 0), "JOBS");
        assert_eq!(invoke(&[], MAX_JOBS + 1), "JOBS");
        assert_eq!(invoke(&[], 1), "ARITY");
        assert_eq!(invoke(&[Value::Bool(true)], 1), "TYPE");
        assert_eq!(invoke(&[Value::Number(f64::NAN)], 1), "NON_FINITE");
        assert_eq!(
            invoke(&[Value::Array(vec![f64::INFINITY])], 1),
            "NON_FINITE"
        );
    }

    #[test]
    fn actual_tensor_values_are_validated_and_returned() {
        let dtype = Kind::I32;
        let defs = [identity(Type::Tensor { dtype, rank: 1 })];
        let key = defs[0].key();
        let tensor = |n: &str| {
            Value::Tensor(Tensor {
                shape: vec![n.into()],
                data: Vector {
                    dtype,
                    values: vec!["42".into()],
                },
            })
        };
        assert_eq!(
            invoke_subgraph(&defs, &key, &[tensor("2")], 1, 1)
                .unwrap_err()
                .code,
            "SHAPE"
        );
        let result = invoke_subgraph(&defs, &key, &[tensor("1")], 2, 1).unwrap();
        assert_eq!(result.output, tensor("1"));
    }

    #[test]
    fn cancellation_before_entry_or_at_last_step_returns_no_result() {
        let defs = [identity(Type::Number)];
        for pre_cancelled in [true, false] {
            let cancel = Arc::new(AtomicBool::new(pre_cancelled));
            let mut steps = 0;
            let failure = invoke_subgraph_cancellable(
                &defs,
                &defs[0].key(),
                &[Value::Number(2.0)],
                19,
                1,
                cancel.clone(),
                &mut |m| {
                    steps += 1;
                    if m.id.ends_with("/copy") {
                        cancel.store(true, std::sync::atomic::Ordering::Release);
                    }
                },
            )
            .unwrap_err();
            assert_eq!(failure.primary.code, "CANCELLED");
            assert!(failure.related.is_empty());
            assert_eq!(steps, if pre_cancelled { 0 } else { 2 });
        }
    }

    #[test]
    fn repeated_stop_unwinds_once_and_retains_cleanup_error() {
        let mut child = identity(Type::Number);
        child.id = "child".into();
        let mut cleanup = identity(Type::Number);
        cleanup.id = "cleanup".into();
        cleanup
            .graph
            .nodes
            .push(node("off".into(), Op::Constant(Value::Number(0.0)), vec![]));
        cleanup.graph.nodes.push(node(
            "release".into(),
            Op::Divide,
            vec!["copy".into(), "off".into()],
        ));
        cleanup.output = "release".into();
        let mut parent = identity(Type::Number);
        parent.graph.nodes[1].op = Op::Sequence {
            steps: vec![child.key()],
            cleanup: Some(cleanup.key()),
        };
        let defs = [parent, child, cleanup];
        let cancel = Arc::new(AtomicBool::new(false));
        let mut cleanups = 0;
        let failure = invoke_subgraph_cancellable(
            &defs,
            &defs[0].key(),
            &[Value::Number(2.0)],
            20,
            2,
            cancel.clone(),
            &mut |m| {
                if m.id.ends_with("/child@1/slot") {
                    cancel.store(true, std::sync::atomic::Ordering::Release);
                    cancel.store(true, std::sync::atomic::Ordering::Release);
                }
                if m.id.ends_with("/cleanup@1/copy") {
                    cleanups += 1;
                }
            },
        )
        .unwrap_err();
        assert_eq!(cleanups, 1);
        assert_eq!(failure.primary.code, "CANCELLED");
        assert_eq!(failure.related.len(), 1);
        assert_eq!(failure.related[0].code, "DIV_ZERO");
        assert!(failure.related[0].node.ends_with("/cleanup@1/release"));
    }
}
