//! Run one validated, versioned definition on a native phased schedule.
use crate::{
    CallResult, RunControl, Runtime,
    invoke::argument_types,
    task_group::Cancellation,
    timed_region::{RegionPlan, RegionSample, run_region},
};
use onm_core::{Diagnostic, GraphRef, Subgraph, Value, plan_invocation};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// Plan once before starting the clock. Each callback owns an independent
/// frame and budget, with identical arguments and a zero-based call ID.
/// Only the last result is retained. Cancellation and failures return no
/// partial samples or outputs. Active nodes may finish before cancellation.
pub fn run_timed_subgraph(
    defs: &[Subgraph],
    key: &GraphRef,
    args: &[Value],
    plan: RegionPlan,
    stop: &Cancellation,
) -> Result<(Vec<RegionSample>, CallResult), Diagnostic> {
    let types = argument_types(args, key, &key.id)?;
    let program = plan_invocation(defs, key, &types, &key.id)?;
    let refs: Vec<_> = args.iter().collect();
    let mut last = None;
    let mut failure = None;
    let cancel = Arc::new(AtomicBool::new(false));
    let samples = run_region(plan, stop, |index| {
        // Relay the scheduler's cancellation token at committed step boundaries.
        // The runtime masks it while entered sequences unwind their cleanups.
        let mut on_step = |_: &crate::Measurement| {
            if stop.is_cancelled() {
                cancel.store(true, Ordering::Release);
            }
        };
        let mut runtime = Runtime::new(defs, &program, 1, None);
        runtime.control = Some(RunControl {
            cancel: cancel.clone(),
            on_step: &mut on_step,
            cleaning: false,
        });
        if stop.is_cancelled() {
            return Err("CANCELLED");
        }
        let result = runtime
            .call(key, &refs, &format!("call_{index}"))
            .map_err(|error| {
                let code = error.code;
                failure = Some(error);
                code
            })?;
        if index + 1 == plan.iterations as usize {
            last = Some(CallResult {
                call_id: index as u64,
                output: result.output,
                exports: result.exports,
            });
        }
        Ok(())
    })
    .map_err(|code| failure.unwrap_or_else(|| Diagnostic::new(code, &key.id)))?;
    Ok((
        samples,
        last.ok_or_else(|| Diagnostic::new("WORKER", &key.id))?,
    ))
}
