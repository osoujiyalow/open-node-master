//! Native virtual DAQ recorder. Stage the CSV on the consumer thread so
//! acquisition, queue or graph failure cannot publish a successful recording.
use super::{Diagnostic, LIMIT, read_project, write_new};
use onm_sdk::acquisition::{Batch, materialize};
use serde_json::json;
use std::{
    io::Write,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

struct Block {
    task: usize,
    channels: Vec<String>,
    unit: String,
    offset: usize,
    rows: Vec<Vec<f64>>,
    times: Vec<f64>,
}

pub fn run(args: &[String], jobs: usize, trace: bool) -> Result<(), Diagnostic> {
    let invalid = || Diagnostic::new("SYNC_CONFIG", "stream");
    let capacity = args[4]
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=65_536).contains(n))
        .ok_or_else(invalid)?;
    let timeout = args[5]
        .parse::<u64>()
        .ok()
        .filter(|n| *n <= 60_000)
        .ok_or_else(invalid)?;
    let enabled = match args.get(6).map(String::as_str) {
        None => true,
        Some("no-display") => false,
        _ => return Err(invalid()),
    };
    let project = read_project(&args[2])?;
    if Batch::prepare(&project)?.is_empty() {
        return Err(Diagnostic::new("DAQ", "acquire"));
    }
    let captured = Arc::new(OnceLock::new());
    let result = captured.clone();
    let csv = Arc::new(Mutex::new(
        b"task,channel,index,time_ms,value,unit\n".to_vec(),
    ));
    let sink = csv.clone();
    let latest = Arc::new(Mutex::new(None));
    let display = latest.clone();
    let status = onm_engine::stream::produce(
        capacity,
        Duration::from_millis(timeout),
        move |send| {
            let q = materialize(&project, |f| {
                if f.rows.is_empty() {
                    return Ok(());
                }
                send(Arc::new(Block {
                    task: f.task,
                    channels: f.channels.to_vec(),
                    unit: f.unit.to_owned(),
                    offset: f.offset,
                    rows: f.rows.to_vec(),
                    times: f.times_ms,
                }))
                .map_err(|code| Diagnostic::new(code, f.name))
            });
            let status = q.as_ref().map(|_| ()).map_err(|e| e.code);
            result.set(q).ok();
            status
        },
        move |block: Arc<Block>| {
            let mut out = sink.lock().map_err(|_| "WORKER")?;
            for (i, row) in block.rows.iter().enumerate() {
                for (ch, value) in block.channels.iter().zip(row) {
                    writeln!(
                        out,
                        "{},{},{},{},{},{}",
                        block.task,
                        ch,
                        block.offset + i,
                        block.times[i],
                        value,
                        block.unit
                    )
                    .map_err(|_| "IO")?;
                    if out.len() > LIMIT {
                        return Err("LIMIT");
                    }
                }
            }
            Ok(())
        },
        move |version, block| {
            if !enabled {
                return false;
            }
            let snapshot = json!({"version":version,"task":block.task,"channels":block.channels,"time_ms":block.times.last(),"values":block.rows.last()});
            if trace {
                eprintln!("@latest {snapshot}");
            }
            *display.lock().expect("sole display writer") = Some(snapshot);
            true
        },
    );
    if let Err(code) = status {
        if let Some(Err(e)) = captured.get() {
            if e.code == code {
                return Err(e.clone());
            }
        }
        return Err(Diagnostic::new(code, "stream"));
    }
    let graph = captured
        .get()
        .ok_or_else(|| Diagnostic::new("WORKER", "stream"))?
        .as_ref()
        .map_err(Clone::clone)?;
    let report = onm_engine::run_project(graph, jobs)?;
    let out = csv.lock().map_err(|_| Diagnostic::new("WORKER", "save"))?;
    let preview = latest
        .lock()
        .map_err(|_| Diagnostic::new("WORKER", "display"))?;
    let bytes = write_new(&args[3], &out)?;
    println!(
        "{}",
        json!({"bytes":bytes,"latest":*preview,"outputs":report.outputs})
    );
    Ok(())
}
