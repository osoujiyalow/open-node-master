//! Bilingual command line for inspecting and running pure ONM graphs.
#![forbid(unsafe_code)]
mod bridge;
mod convert;
mod state;
#[cfg(not(target_os = "wasi"))]
mod stream;
#[cfg(not(target_os = "wasi"))]
mod timing;
use onm_sdk::acquisition::{Batch, materialize};
mod debug;
mod plugin;
use onm_core::i18n::Lang;
#[cfg(not(target_os = "wasi"))]
use onm_core::validate_project;
use onm_core::{Diagnostic, Project};
use std::{env, fs::File, io::Read, process::ExitCode};

const LIMIT: usize = 8 * 1024 * 1024;

fn read_project(path: &str) -> Result<Project, Diagnostic> {
    let file = File::open(path).map_err(|_| Diagnostic::new("IO", path))?;
    Project::read(&read_limited(file, path)?)
}

fn read_limited(input: impl Read, path: &str) -> Result<Vec<u8>, Diagnostic> {
    let mut bytes = Vec::new();
    input
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Diagnostic::new("IO", path))?;
    if bytes.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", path));
    }
    Ok(bytes)
}

fn encode(project: &Project) -> Result<Vec<u8>, Diagnostic> {
    let bytes = project.to_v2_bytes()?;
    if bytes.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    Ok(bytes)
}

// Publish only as a new file. Refuse even a symlink to an existing destination.
#[cfg(not(target_os = "wasi"))]
fn migrate(source: &str, destination: &str) -> Result<usize, Diagnostic> {
    let project = read_project(source)?;
    validate_project(&project)?;
    let bytes = encode(&project)?;
    validate_project(&Project::read(&bytes)?)?;
    write_new(destination, &bytes)
}

#[cfg(not(target_os = "wasi"))]
fn write_new(destination: &str, bytes: &[u8]) -> Result<usize, Diagnostic> {
    use std::io::Write;
    let mut file = File::create_new(destination).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::AlreadyExists {
            "EXISTS"
        } else {
            "IO"
        };
        Diagnostic::new(code, destination)
    })?;
    if file.write_all(bytes).and_then(|_| file.sync_all()).is_err() {
        drop(file);
        let _ = std::fs::remove_file(destination);
        return Err(Diagnostic::new("IO", destination));
    }
    Ok(bytes.len())
}

fn app(lang: &mut Lang) -> Result<(), Diagnostic> {
    let arg = || Diagnostic::new("ARGUMENT", "");
    let mut args = env::args_os()
        .skip(1)
        .map(|a| a.into_string().map_err(|_| Diagnostic::new("UTF8", "")))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .peekable();
    let mut jobs = 1;
    let mut trace = false;
    while let Some(opt) = args.peek() {
        match opt.as_str() {
            "--lang" => {
                args.next();
                *lang = match args.next().as_deref() {
                    Some("en") => Lang::En,
                    Some("ja") => Lang::Ja,
                    _ => return Err(arg()),
                };
            }
            "--jobs" => {
                args.next();
                jobs = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .filter(|n| (1..=onm_engine::MAX_JOBS).contains(n))
                    .ok_or_else(|| Diagnostic::new("JOBS", ""))?;
            }
            "--trace" => {
                args.next();
                trace = true;
            }
            _ => break,
        }
    }
    let rest = args.collect::<Vec<_>>();
    let cmd = rest.first().map(String::as_str);
    match (cmd, rest.get(1), rest.len()) {
        (None | Some("--help" | "-h"), None, _) => {
            println!(
                "{} · Phase 11A\nonm-cli [--lang ja|en] [--jobs 1..64] [--trace] bridge inspect csv|tsv|onm FILE | bridge convert csv|tsv|onm FILE onm|csv|tsv DEST | state run PROJECT.onm STEPS.json | timing run PLAN.json NEW.csv | timing analyze PERIOD_NS STARTS.json | daq capabilities | daq simulate FILE | daq record PROJECT CSV | daq stream PROJECT CSV CAPACITY TIMEOUT_MS [no-display] | check FILE | run FILE | migrate INPUT OUTPUT | search QUERY | plugin inspect|pack|build|insert|run ... | languages | import python|rust INPUT OUTPUT | export python|rust INPUT OUTPUT",
                onm_core::DISPLAY_NAME
            );
            println!(
                "{}",
                match lang {
                    Lang::Ja =>
                        "check 検証のみ / run 実行 / migrate 新規ファイルへ移行 / search ノード検索 / --trace 各ノードの実測時間",
                    Lang::En =>
                        "check validates only / run executes / migrate writes a new v2 file / search finds nodes / --trace prints node timings",
                }
            );
        }
        (Some("--version" | "-V"), None, _) => {
            println!("{} {}", onm_core::DISPLAY_NAME, onm_core::VERSION)
        }
        (Some("plugin"), Some(flag), 2) if flag == "--help" || flag == "-h" => {
            println!(
                "onm-cli plugin inspect FILE.onmp
onm-cli plugin pack PROJECT.onm ENTRY ENTRY_VERSION ID VERSION JA EN DEST.onmp
onm-cli plugin build python|rust SOURCE ID VERSION JA EN DEST.onmp
onm-cli plugin insert FILE.onmp BASE.onm ARGS_JSON DEST.onm --allow-pure
onm-cli plugin run FILE.onmp ARGS_JSON --allow-pure"
            );
            println!(
                "{}",
                match lang {
                    Lang::Ja =>
                        "引数は JSON 配列です。挿入と実行には毎回許可が必要です。出力先は新規ファイルを指定してください。",
                    Lang::En =>
                        "Pass a JSON array. Grant insert or run per call. Use a new output file.",
                }
            );
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("state"), Some(action), 4) if action == "run" => {
            println!("{}", state::files(&rest[2], &rest[3], jobs)?);
        }
        (Some("editor-state"), None, 1) => println!("{}", state::worker(std::io::stdin())?),
        #[cfg(not(target_os = "wasi"))]
        (Some("timing"), Some(action), 4) if matches!(action.as_str(), "run" | "analyze") => {
            timing::run(&rest)?
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("daq"), Some(action), 6 | 7) if action == "stream" => {
            stream::run(&rest, jobs, trace)?
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("daq"), Some(action), 4) if action == "record" => {
            use std::io::{BufWriter, Write};
            let p = read_project(&rest[2])?;
            if Batch::prepare(&p)?.is_empty() {
                return Err(Diagnostic::new("DAQ", "acquire"));
            }
            let io = |_: std::io::Error| Diagnostic::new("IO", &rest[3]);
            let mut out = BufWriter::new(File::create_new(&rest[3]).map_err(io)?);
            writeln!(out, "task,channel,index,time_ms,value,unit").map_err(io)?;
            let q = materialize(&p, |frame| {
                for (i, row) in frame.rows.iter().enumerate() {
                    for (ch, v) in frame.channels.iter().zip(row) {
                        writeln!(
                            out,
                            "{},{},{},{},{},{}",
                            frame.task,
                            ch,
                            frame.offset + i,
                            frame.times_ms[i],
                            v,
                            frame.unit
                        )
                        .map_err(io)?;
                    }
                }
                out.flush().map_err(io)
            })?;
            let r = onm_engine::run_project(&q, jobs)?;
            println!("{}", serde_json::json!(r.outputs));
        }
        (Some("daq"), Some(action), 2) if action == "capabilities" => println!(
            "{}",
            serde_json::json!({"device":"mock0","channels":onm_sdk::daq::CHANNELS,"max_rows":onm_sdk::daq::LIMIT,"max_hz":100000,"clock":"virtual","physical":false})
        ),
        (Some("daq"), Some(action), 3) if action == "simulate" => {
            let path = &rest[2];
            let bytes = if path == "-" {
                read_limited(std::io::stdin(), path)?
            } else {
                read_limited(
                    File::open(path).map_err(|_| Diagnostic::new("IO", path))?,
                    path,
                )?
            };
            let raw =
                onm_core::parse_unique_json(&bytes).map_err(|_| Diagnostic::new("JSON", path))?;
            let plan = serde_json::from_value(raw).map_err(|_| Diagnostic::new("DAQ", path))?;
            let record = onm_sdk::daq::Task::new(plan)?.run()?;
            println!("{}", serde_json::to_string(&record).map_err(|_| arg())?);
            if !cfg!(target_os = "wasi") && record.status == "timeout" {
                return Err(Diagnostic::new("TIMEOUT", "daq"));
            }
            if !cfg!(target_os = "wasi") && record.status == "overflow" {
                return Err(Diagnostic::new("LIMIT", "capacity"));
            }
        }
        (Some("editor-bridge"), Some(fmt), 3) => bridge::worker(fmt, &rest[2])?,
        #[cfg(not(target_os = "wasi"))]
        (Some("bridge"), _, _) => bridge::native(&rest[1..])?,
        (Some("editor-plugin"), Some(action), 2) => plugin::worker(action)?,
        #[cfg(not(target_os = "wasi"))]
        (Some("plugin"), _, _) => println!("{}", plugin::execute(&rest[1..])?),
        (Some("languages"), None, 1) => println!("{}", onm_convert::languages()),
        (Some("search"), Some(q), 2) => {
            for hit in lang.search(q) {
                println!("{hit}")
            }
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("migrate"), Some(source), 3) => {
            let count = migrate(source, &rest[2])?;
            println!("{} {count} B", lang.message("MIGRATED"));
        }
        (Some(command @ ("run" | "check")), Some(path), 2) => {
            let p = read_project(path)?;
            if command == "check" {
                Batch::prepare(&p)?;
                println!("{}", lang.message("VALID"));
            } else {
                let q = materialize(&p, |_| Ok(()))?;
                let r = onm_engine::run_project(&q, jobs)?;
                if trace {
                    for m in r.trace {
                        eprintln!("[{}] {:?} {} ns", m.level, m.id, m.elapsed.as_nanos());
                    }
                }
                eprintln!("{} {} ns", lang.message("ELAPSED"), r.elapsed.as_nanos());
                println!(
                    "{}",
                    serde_json::to_string(&r.outputs).map_err(|_| Diagnostic::new("JSON", ""))?
                );
            }
        }
        #[cfg(not(target_os = "wasi"))]
        (Some(action @ ("import" | "export")), Some(target), 4) => {
            convert::files(action, target, &rest[2], &rest[3], *lang)?
        }
        (Some("editor-convert"), Some(action), 3) => convert::worker(action, &rest[2], *lang)?,
        (Some("editor-debug"), None, 1) => debug::session(*lang)?,
        (Some(command @ ("editor-check" | "editor-run" | "editor-draft")), None, 1) => {
            let mut bytes = Vec::new();
            std::io::stdin()
                .take((LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| Diagnostic::new("IO", ""))?;
            println!("{}", editor(&bytes, command, *lang)?);
        }
        _ => return Err(arg()),
    }
    Ok(())
}
fn main() -> ExitCode {
    let mut lang = Lang::Ja;
    match app(&mut lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[{}] {} {:?}", e.code, lang.message(e.code), e.node);
            ExitCode::from(2)
        }
    }
}

// Browser transport. Validate the original bytes before JavaScript parses any keys.
fn editor(bytes: &[u8], command: &str, lang: Lang) -> Result<serde_json::Value, Diagnostic> {
    use serde_json::json;
    if bytes.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    let project = Project::read(bytes)?;
    if command == "editor-draft" {
        // Incomplete wiring may be saved. Ambiguous identities cannot be edited safely.
        if project.subgraphs.len() > 256 {
            return Err(Diagnostic::new("LIMIT", ""));
        }
        let mut keys = std::collections::BTreeSet::new();
        for d in &project.subgraphs {
            if !keys.insert(d.key()) {
                return Err(Diagnostic::new("DUPLICATE_GRAPH", &d.id));
            }
        }
        for graph in
            std::iter::once(&project.graph).chain(project.subgraphs.iter().map(|d| &d.graph))
        {
            let links: usize = graph
                .nodes
                .iter()
                .map(|n| n.inputs.len() + n.after.len())
                .sum();
            if graph.nodes.len() > 1024 || links > 4096 {
                return Err(Diagnostic::new("LIMIT", ""));
            }
            let mut ids = std::collections::BTreeSet::new();
            for n in &graph.nodes {
                if n.id.is_empty() || !ids.insert(&n.id) {
                    return Err(Diagnostic::new("DUPLICATE_ID", &n.id));
                }
            }
        }
        let issue = Batch::prepare(&project)
            .err()
            .map(|e| format!("[{}] {} {:?}", e.code, lang.message(e.code), e.node));
        let document =
            String::from_utf8(encode(&project)?).map_err(|_| Diagnostic::new("UTF8", ""))?;
        return Ok(
            json!({"issue":issue, "document":document, "sourceVersion":project.schema_version}),
        );
    }
    if command == "editor-check" {
        Batch::prepare(&project)?;
        return Ok(json!({"valid":true}));
    }
    let acquired = materialize(&project, |frame| {
        if cfg!(target_os = "wasi") {
            eprintln!("@daq {}", serde_json::json!(frame));
        }
        Ok(())
    })?;
    let result = onm_engine::run_project(&acquired, 1)?;
    let trace: Vec<_> = result
        .trace
        .iter()
        .map(|m| json!({"id":m.id,"level":m.level,"ns":m.elapsed.as_nanos()}))
        .collect();
    Ok(json!({"outputs":result.outputs,"ns":result.elapsed.as_nanos(),"trace":trace}))
}

#[test]
fn editor_check_has_no_execution_or_trace() {
    let input = include_bytes!("../../../examples/bilingual.onm");
    assert_eq!(
        editor(input, "editor-check", Lang::Ja).unwrap(),
        serde_json::json!({"valid":true})
    );
    let result = editor(input, "editor-run", Lang::Ja).unwrap();
    assert_eq!(result["outputs"]["show_value"], 42.0);
    assert_eq!(result["trace"].as_array().unwrap().len(), 11);
    assert_eq!(
        editor(&[255], "editor-check", Lang::Ja).unwrap_err().code,
        "UTF8"
    );
}

#[test]
fn editor_draft_keeps_incomplete_wiring_but_refuses_ambiguous_ids() {
    let draft = br#"{"schema_version":1,"graph":{"nodes":[{"id":"x","op":"add"}]}}"#;
    let warning = editor(draft, "editor-draft", Lang::En).unwrap();
    assert!(warning["issue"].is_string());
    assert!(editor(draft, "editor-run", Lang::En).is_err());
    let duplicate =
        br#"{"schema_version":1,"graph":{"nodes":[{"id":"x","op":"add"},{"id":"x","op":"sum"}]}}"#;
    assert_eq!(
        editor(duplicate, "editor-draft", Lang::Ja)
            .unwrap_err()
            .code,
        "DUPLICATE_ID"
    );
}
