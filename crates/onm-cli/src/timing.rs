//! Native timing probes. All CSV formatting happens after the workers join.
use super::{LIMIT, read_limited, write_new};
use onm_core::{Diagnostic, WaitMode};
use onm_engine::{
    periodic::{self, Plan, Trace},
    task_group::Cancellation,
    timing::analyze_ns,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs::File, io::Write};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lane {
    id: String,
    mode: WaitMode,
    period_us: u32,
    offset_us: u32,
    work_us: Vec<u32>,
}

#[derive(Serialize)]
struct Analysis {
    intervals_ns: Vec<Option<u64>>,
    jitter_ns: Vec<Option<i128>>,
    max_abs_jitter_ns: Option<u64>,
}

fn read<T: serde::de::DeserializeOwned>(source: &str) -> Result<T, Diagnostic> {
    let file = File::open(source).map_err(|_| Diagnostic::new("IO", source))?;
    let bytes = read_limited(file, source)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| Diagnostic::new("UTF8", source))?;
    serde_json::from_str(text).map_err(|_| Diagnostic::new("TIME_CONFIG", source))
}

fn analyze(period: &str, source: &str) -> Result<(), Diagnostic> {
    let period = period
        .parse::<u64>()
        .ok()
        .filter(|&n| n != 0)
        .ok_or_else(|| Diagnostic::new("TIME_CONFIG", "period_ns"))?;
    let starts: Vec<u64> = read(source)?;
    if starts.len() > 100_000 {
        return Err(Diagnostic::new("LIMIT", source));
    }
    let stats = analyze_ns(&starts, period).map_err(|code| Diagnostic::new(code, source))?;
    // A signed deviation can be less than i64::MIN. Serialize directly,
    // without an intermediate serde_json::Value or floating-point conversion.
    let result = serde_json::to_string(&Analysis {
        intervals_ns: stats.intervals,
        jitter_ns: stats.jitter,
        max_abs_jitter_ns: stats.max_jitter,
    })
    .map_err(|_| Diagnostic::new("JSON", source))?;
    if result.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", source));
    }
    println!("{result}");
    Ok(())
}

fn validate(lanes: &[Lane]) -> Result<(), Diagnostic> {
    if !(1..=16).contains(&lanes.len()) {
        return Err(Diagnostic::new("TIME_CONFIG", "lanes"));
    }
    let mut ids = BTreeSet::new();
    for (i, lane) in lanes.iter().enumerate() {
        let id = lane.id.as_str();
        if id.trim().is_empty()
            || id != id.trim()
            || id.len() > 128
            || id.chars().any(char::is_control)
            || id.contains([',', '"', '\u{feff}'])
            || id.starts_with(['=', '+', '-', '@'])
            || !ids.insert(id)
        {
            return Err(Diagnostic::new("TIME_CONFIG", &format!("lane[{i}].id")));
        }
        if !(1..=60_000_000).contains(&lane.period_us)
            || !(1..=10_000).contains(&lane.work_us.len())
        {
            return Err(Diagnostic::new("TIME_CONFIG", id));
        }
        // A conservative nominal budget. OS wake-up delays can add time.
        let total = u64::from(lane.offset_us)
            + lane
                .work_us
                .iter()
                .map(|&work| u64::from(work) + u64::from(lane.period_us))
                .sum::<u64>();
        if total > 60_000_000 {
            return Err(Diagnostic::new("LIMIT", id));
        }
    }
    Ok(())
}

fn append(csv: &mut Vec<u8>, lane: &Lane, trace: &Trace) -> Result<Value, Diagnostic> {
    let period = u64::from(lane.period_us) * 1_000;
    let id = &lane.id;
    let stats = analyze_ns(&trace.starts_ns, period).map_err(|code| Diagnostic::new(code, id))?;
    let mut overruns = 0;
    for (i, &start) in trace.starts_ns.iter().enumerate() {
        let finish = trace.finishes_ns[i];
        let deadline = trace.deadlines_ns[i];
        let overrun = finish.saturating_sub(deadline);
        if overrun != 0 {
            overruns += 1;
        }
        let interval = i
            .checked_sub(1)
            .and_then(|n| stats.intervals[n])
            .map(|v| v.to_string())
            .unwrap_or_default();
        let jitter = i
            .checked_sub(1)
            .and_then(|n| stats.jitter[n])
            .map(|v| v.to_string())
            .unwrap_or_default();
        let skipped = trace.skipped[i];
        writeln!(
            csv,
            "{id},{i},{start},{finish},{deadline},{interval},{jitter},{overrun},{skipped}"
        )
        .map_err(|_| Diagnostic::new("IO", id))?;
        if csv.len() > LIMIT {
            return Err(Diagnostic::new("LIMIT", id));
        }
    }
    Ok(
        json!({"id":id, "samples":trace.starts_ns.len(), "period_ns":period,
              "max_abs_jitter_ns":stats.max_jitter, "overruns":overruns,
              "skipped":trace.skipped.iter().sum::<u64>()}),
    )
}

fn measure(source: &str, destination: &str) -> Result<(), Diagnostic> {
    let mut lanes: Vec<Lane> = read(source)?;
    validate(&lanes)?;
    ensure_new(destination)?;
    let plans = lanes
        .iter_mut()
        .map(|lane| Plan {
            mode: lane.mode,
            period_us: lane.period_us,
            offset_us: lane.offset_us,
            work_us: std::mem::take(&mut lane.work_us),
        })
        .collect();
    let traces =
        periodic::run(plans, Cancellation::new()).map_err(|code| Diagnostic::new(code, source))?;
    let mut csv =
        b"id,iteration,start_ns,finish_ns,deadline_ns,interval_ns,jitter_ns,overrun_ns,skipped\n"
            .to_vec();
    let mut summaries = Vec::new();
    for (lane, trace) in lanes.iter().zip(&traces) {
        summaries.push(append(&mut csv, lane, trace)?);
    }
    let bytes = write_new(destination, &csv)?;
    println!("{}", json!({"bytes":bytes,"lanes":summaries}));
    Ok(())
}

pub(super) fn ensure_new(destination: &str) -> Result<(), Diagnostic> {
    // Fail fast before starting a potentially long probe. write_new still
    // performs an atomic create_new in case another writer wins the race.
    let path = std::path::Path::new(destination);
    if path.file_name().is_none()
        || path
            .parent()
            .is_some_and(|parent| !parent.as_os_str().is_empty() && !parent.is_dir())
    {
        return Err(Diagnostic::new("IO", destination));
    }
    match std::fs::symlink_metadata(destination) {
        Ok(_) => return Err(Diagnostic::new("EXISTS", destination)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(Diagnostic::new("IO", destination)),
    }
    Ok(())
}

fn region(path: &str, source: &str, destination: &str) -> Result<(), Diagnostic> {
    use onm_engine::{run_timed_subgraph, timed_region::RegionPlan};
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Request {
        target: onm_core::GraphRef,
        args: Vec<onm_core::Value>,
        period_us: u32,
        phase_us: u32,
        iterations: u32,
        strict: bool,
    }
    let project = super::read_project(path)?;
    if project.schema_version != 2 {
        return Err(Diagnostic::new("VERSION", "/schema_version"));
    }
    let bytes = read_limited(
        File::open(source).map_err(|_| Diagnostic::new("IO", source))?,
        source,
    )?;
    let invalid = || Diagnostic::new("JSON", source);
    let raw = onm_core::parse_unique_json(&bytes).map_err(|_| invalid())?;
    if !raw["target"].is_object() {
        return Err(invalid());
    }
    super::recursive_cli::validate_args(&raw["args"]).map_err(|_| invalid())?;
    let request: Request = serde_json::from_value(raw).map_err(|_| invalid())?;
    let plan = RegionPlan {
        period_us: request.period_us,
        phase_us: request.phase_us,
        iterations: request.iterations,
        strict: request.strict,
    };
    if plan.strict {
        return Err(Diagnostic::new("UNSUPPORTED", source));
    }
    if u64::from(plan.period_us) * u64::from(plan.iterations) + u64::from(plan.phase_us)
        > 60_000_000
    {
        return Err(Diagnostic::new("LIMIT", source));
    }
    ensure_new(destination)?;
    let (trace, last) = run_timed_subgraph(
        &project.subgraphs,
        &request.target,
        &request.args,
        plan,
        &Cancellation::new(),
    )?;
    let mut csv = b"index,target_ns,start_ns,finish_ns,deadline_ns,overrun_ns,skipped\n".to_vec();
    for (index, sample) in trace.iter().enumerate() {
        writeln!(
            csv,
            "{index},{},{},{},{},{},{}",
            sample.target_ns,
            sample.start_ns,
            sample.finish_ns,
            sample.deadline_ns,
            sample.overrun_ns,
            sample.skipped
        )
        .map_err(|_| Diagnostic::new("IO", destination))?;
    }
    #[derive(Serialize)]
    struct Summary {
        iterations: u32,
        output: onm_core::Value,
        exports: std::collections::BTreeMap<String, onm_core::Value>,
    }
    let summary = serde_json::to_string(&Summary {
        iterations: plan.iterations,
        output: last.output,
        exports: last.exports,
    })
    .map_err(|_| invalid())?;
    if summary.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", "output"));
    }
    write_new(destination, &csv)?;
    println!("{summary}");
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), Diagnostic> {
    match args {
        [_, action, path, source, dest] if action == "region" => region(path, source, dest),
        [_, action, source, dest] if action == "run" => measure(source, dest),
        [_, action, period, source] if action == "analyze" => analyze(period, source),
        _ => Err(Diagnostic::new("ARGUMENT", "timing")),
    }
}
