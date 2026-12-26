//! Bilingual command line for inspecting and running pure ONM graphs.
#![forbid(unsafe_code)]
mod bridge;
mod conflict_layout;
mod conflicts;
mod convert;
mod measurement;
mod signal;
mod state;
#[cfg(not(target_os = "wasi"))]
mod stream;
mod sync_capture;
#[cfg(not(target_os = "wasi"))]
mod timing;
use onm_sdk::acquisition::{Batch, materialize};
mod cycles;
mod debug;
mod debug_config;
mod diff;
mod plugin;
mod recursive_cli;
mod region;
mod regression;
mod report;
mod semantic;
mod transfers;
use onm_core::i18n::Lang;
#[cfg(not(target_os = "wasi"))]
use onm_core::validate_project;
use onm_core::{Diagnostic, Project};
use onm_engine::RunFailure;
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
    project.to_v2_bytes_with_limit(LIMIT)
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

// Stream CLI results without expanding every element into a JSON value.
fn write_outputs(
    outputs: &std::collections::BTreeMap<String, onm_core::Value>,
) -> Result<(), Diagnostic> {
    use std::io::{BufWriter, Write};
    let mut out = BufWriter::new(std::io::stdout().lock());
    serde_json::to_writer(&mut out, outputs)
        .map_err(|e| Diagnostic::new(if e.is_io() { "IO" } else { "JSON" }, ""))?;
    writeln!(out)
        .and_then(|()| out.flush())
        .map_err(|_| Diagnostic::new("IO", ""))
}

#[cfg(not(target_os = "wasi"))]
fn select_definition(project: &Project, bytes: &[u8]) -> Result<onm_core::GraphRef, Diagnostic> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Request {
        candidates: Vec<onm_core::GraphRef>,
        inputs: Vec<serde_json::Value>,
    }
    let request: Request = onm_core::parse_unique_json(bytes)
        .and_then(serde_json::from_value)
        .map_err(|_| Diagnostic::new("JSON", "request"))?;
    let mut inputs = Vec::with_capacity(request.inputs.len());
    for (index, raw) in request.inputs.into_iter().enumerate() {
        let invalid = || Diagnostic::new("JSON", &format!("/inputs/{index}"));
        let ty: onm_core::Type = serde_json::from_value(raw.clone()).map_err(|_| invalid())?;
        // Reject alternate serde enum spellings such as {"number":null}.
        if serde_json::to_value(ty).map_err(|_| invalid())? != raw {
            return Err(invalid());
        }
        inputs.push(ty);
    }
    onm_core::select_implementation(&project.subgraphs, &request.candidates, &inputs)
}

#[cfg(not(target_os = "wasi"))]
fn describe_subgraph(project: &Project, bytes: &[u8], lang: Lang) -> Result<String, Diagnostic> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Request {
        target: onm_core::GraphRef,
        #[serde(default)]
        descriptions: std::collections::BTreeMap<String, String>,
    }
    let request: Request = onm_core::parse_unique_json(bytes)
        .and_then(serde_json::from_value)
        .map_err(|_| Diagnostic::new("JSON", "request"))?;
    onm_sdk::subgraph_help(
        &project.subgraphs,
        &request.target,
        &request.descriptions,
        lang,
    )
}

fn print_target_plan(project: &Project, target: &str) -> Result<(), Diagnostic> {
    use onm_sdk::target_plan::{Target, plan_target};
    let target = match target {
        "compute" => Target::Compute,
        "mock" => Target::Mock,
        _ => return Err(Diagnostic::new("ARGUMENT", "target")),
    };
    let plan = plan_target(project, target)?;
    let json = serde_json::to_string(&plan).map_err(|_| Diagnostic::new("JSON", ""))?;
    println!("{json}");
    Ok(())
}

fn app(lang: &mut Lang) -> Result<(), RunFailure> {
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
                    _ => return Err(arg().into()),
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
                "{} · Phase 11HI\nonm-cli [--lang ja|en] [--jobs 1..64] [--trace] signal FILE.json | mean COLUMN DIGITS FILE... | bridge inspect csv|tsv|onm FILE | bridge convert csv|tsv|onm FILE onm|csv|tsv DEST | state run PROJECT.onm STEPS.json | timing region PROJECT PLAN.json NEW.csv | timing run PLAN.json NEW.csv | timing analyze PERIOD_NS STARTS.json | daq capabilities | daq simulate FILE | daq sync FILE | daq record PROJECT CSV | daq stream PROJECT CSV CAPACITY TIMEOUT_MS [no-display] | check FILE | run FILE | check-region|run-region [--define NAME true|false]... [--region ID NAME FILE]... | conflicts BASE LOCAL EXTERNAL | run-record-calls PROJECT NEW.json | run-record-transfers PROJECT RUN_ID NEW.json | replay-transfers EVENTS.json SPEED | regression REQUEST.json | report REQUEST.json | cycles PROJECT | call-history EVENTS.json | run-recursive PROJECT REQUEST.json | subgraph-help PROJECT REQUEST.json | bind-implementation PROJECT CALL_ID CANDIDATES.json NEW.onm | select-implementation PROJECT REQUEST.json | plan-target compute|mock FILE | resolve-path BASE RELATIVE | diff OLD NEW | migrate INPUT OUTPUT | search QUERY | plugin inspect|pack|build|insert|run ... | languages | import python|rust INPUT OUTPUT | export python|rust INPUT OUTPUT",
                onm_core::DISPLAY_NAME
            );
            println!(
                "{}",
                match lang {
                    Lang::Ja =>
                        "check-region / run-region は条件に合う一つのファイルを選択 / check 検証のみ / run 実行 / conflicts 3版の競合検出 / run-record-calls 実行と履歴保存 / run-record-transfers 実行と配線記録 / replay-transfers 配線記録集計 / cycles 循環経路 / call-history 呼び出し履歴 / run-recursive 深さ制限付き再帰 / subgraph-help 端子の説明 / bind-implementation 配線型から選択し新規保存 / select-implementation 入力型による定義選択 / plan-target 対象環境ごとの実行計画 / resolve-path 相対パスを解決 / diff 処理と配置を比較 / migrate 新規ファイルへ移行 / search ノード検索 / --trace 各ノードの実測時間",
                    Lang::En =>
                        "check-region / run-region select a single matching file / check validates only / run executes / conflicts checks three revisions / run-record-calls records frame events / run-record-transfers executes and records input transfers / replay-transfers schedules observed transfers / cycles traces dependency edges / call-history resolves recorded calls / run-recursive runs a bounded recursive entry / subgraph-help describes ports / bind-implementation writes a typed call to a new file / select-implementation chooses a typed definition / plan-target plans without running / resolve-path resolves a relative path / diff compares graphs and layout / migrate writes a new v2 file / search finds nodes / --trace prints node timings",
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
        #[cfg(not(target_os = "wasi"))]
        (Some("mean"), _, _) => println!("{}", measurement::files(&rest[1..])?),
        #[cfg(not(target_os = "wasi"))]
        (Some("signal"), Some(path), 2) => {
            let file = File::open(path).map_err(|_| Diagnostic::new("IO", path))?;
            println!("{}", signal::run(file)?);
        }
        (Some("editor-signal"), None, 1) => println!("{}", signal::run(std::io::stdin())?),
        (Some("editor-recursive"), None, 1) => {
            let bytes = read_limited(std::io::stdin().lock(), "")?;
            let value = recursive_cli::preview(&bytes)?;
            let output = serde_json::to_string(&value).map_err(|_| arg())?;
            if output.len() > LIMIT {
                return Err(Diagnostic::new("LIMIT", "result").into());
            }
            println!("{}", serde_json::json!({"output":output}));
        }
        (Some("editor-port-help"), Some(index), 2) => {
            let index = index.parse::<usize>().map_err(|_| arg())?;
            let project = Project::read(&read_limited(std::io::stdin().lock(), "")?)?;
            let def = project.subgraphs.get(index).ok_or_else(arg)?;
            let descriptions = def
                .graph
                .nodes
                .iter()
                .filter(|n| !n.label.is_empty())
                .map(|n| (n.id.clone(), n.label.clone()))
                .collect();
            let help =
                onm_sdk::subgraph_help(&project.subgraphs, &def.key(), &descriptions, *lang)?;
            println!("{}", serde_json::json!({"help":help}));
        }
        (Some("editor-bind"), None, 1) => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Binding {
                call_id: String,
                candidates: Vec<onm_core::GraphRef>,
            }
            let bytes = read_limited(std::io::stdin().lock(), "")?;
            let mut parts = bytes.splitn(2, |&b| b == b'\n');
            let request: Binding = onm_core::parse_unique_json(parts.next().ok_or_else(arg)?)
                .and_then(serde_json::from_value)
                .map_err(|_| arg())?;
            let project = Project::read(parts.next().ok_or_else(arg)?)?;
            let updated =
                onm_core::bind_implementation(&project, &request.call_id, &request.candidates)?;
            encode(&updated)?;
            let nodes = &updated.graph.nodes;
            let call = nodes
                .iter()
                .find(|n| n.id == request.call_id)
                .ok_or_else(arg)?;
            println!(
                "{}",
                serde_json::json!({"op":call.op,"inputs":call.inputs,"casts":&nodes[project.graph.nodes.len()..]})
            );
        }
        (Some("editor-measurement"), None, 1) => println!("{}", measurement::worker()?),
        (Some("editor-state"), None, 1) => println!("{}", state::worker(std::io::stdin())?),
        #[cfg(not(target_os = "wasi"))]
        (Some("timing"), _, _) => timing::run(&rest)?,
        #[cfg(not(target_os = "wasi"))]
        (Some("daq"), Some(action), 6 | 7) if action == "stream" => {
            stream::run(&rest, jobs, trace)?
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("daq"), Some(action), 4) if action == "record" => {
            use std::io::{BufWriter, Write};
            let p = read_project(&rest[2])?;
            if Batch::prepare(&p)?.is_empty() {
                return Err(Diagnostic::new("DAQ", "acquire").into());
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
            write_outputs(&r.outputs)?;
        }
        (Some("daq"), Some(action), 2) if action == "capabilities" => println!(
            "{}",
            serde_json::json!({"device":"mock0","channels":onm_sdk::daq::CHANNELS,"max_rows":onm_sdk::daq::LIMIT,"max_hz":100000,"clock":"virtual","physical":false})
        ),
        (Some("daq"), Some(action), 3) if matches!(action.as_str(), "simulate" | "sync") => {
            let path = &rest[2];
            let bytes = if path == "-" {
                read_limited(std::io::stdin(), path)?
            } else {
                read_limited(
                    File::open(path).map_err(|_| Diagnostic::new("IO", path))?,
                    path,
                )?
            };
            if action == "sync" {
                let (report, failure) = sync_capture::simulate(&bytes)?;
                println!("{report}");
                if !cfg!(target_os = "wasi") {
                    if let Some(error) = failure {
                        return Err(error.into());
                    }
                }
                return Ok(());
            }
            let raw =
                onm_core::parse_unique_json(&bytes).map_err(|_| Diagnostic::new("JSON", path))?;
            let plan = serde_json::from_value(raw).map_err(|_| Diagnostic::new("DAQ", path))?;
            let record = onm_sdk::daq::Task::new(plan)?.run()?;
            println!("{}", serde_json::to_string(&record).map_err(|_| arg())?);
            if !cfg!(target_os = "wasi") && record.status == "timeout" {
                return Err(Diagnostic::new("TIMEOUT", "daq").into());
            }
            if !cfg!(target_os = "wasi") && record.status == "overflow" {
                return Err(Diagnostic::new("LIMIT", "capacity").into());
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
        (Some("conflicts"), Some(base), 4) => conflict_layout::run(
            &read_project(base)?,
            &read_project(&rest[2])?,
            &read_project(&rest[3])?,
        )?,
        #[cfg(not(target_os = "wasi"))]
        (Some("run-record-calls"), Some(path), 3) => {
            debug::record_calls(&read_project(path)?, &rest[2])?
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("run-record-transfers"), Some(path), 4) => {
            transfers::record(&read_project(path)?, &rest[2], &rest[3])?
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("replay-transfers"), Some(path), 3) => {
            let bytes = read_limited(
                File::open(path).map_err(|_| Diagnostic::new("IO", path))?,
                path,
            )?;
            transfers::schedule(&bytes, &rest[2])?;
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("cycles"), Some(path), 2) => cycles::report(&read_project(path)?)?,
        (Some("editor-debug-config"), Some(user), 3) => debug_config::validate(
            &read_limited(std::io::stdin().lock(), "debug_config")?,
            user,
            &rest[2],
        )?,
        (Some(kind @ ("regression" | "report")), Some(path), 2) => {
            let bytes = if path == "-" {
                read_limited(std::io::stdin().lock(), kind)?
            } else {
                read_limited(
                    File::open(path).map_err(|_| Diagnostic::new("IO", path))?,
                    path,
                )?
            };
            if kind == "report" {
                report::run(&bytes)?;
            } else {
                regression::run(&bytes)?;
            }
        }
        (Some("editor-transfers"), Some(speed), 2) => {
            transfers::view(&read_limited(std::io::stdin().lock(), "events")?, speed)?
        }
        (Some("editor-cycles"), None, 1) => cycles::report(&Project::read(&read_limited(
            std::io::stdin().lock(),
            "project",
        )?)?)?,
        #[cfg(not(target_os = "wasi"))]
        (Some("call-history"), Some(path), 2) => {
            let bytes = read_limited(
                File::open(path).map_err(|_| Diagnostic::new("IO", path))?,
                path,
            )?;
            let records = debug::history(&bytes, path)?;
            let json =
                serde_json::to_string(&records).map_err(|_| Diagnostic::new("JSON", path))?;
            if json.len() > LIMIT {
                return Err(Diagnostic::new("LIMIT", path).into());
            }
            println!("{json}");
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("run-recursive"), Some(path), 3) => {
            let project = read_project(path)?;
            let file = File::open(&rest[2]).map_err(|_| Diagnostic::new("IO", &rest[2]))?;
            let output = recursive_cli::run(project, &read_limited(file, &rest[2])?)?;
            serde_json::to_writer(std::io::stdout().lock(), &output)
                .map_err(|_| Diagnostic::new("IO", "stdout"))?;
            println!();
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("subgraph-help"), Some(path), 3) => {
            let project = read_project(path)?;
            let file = File::open(&rest[2]).map_err(|_| Diagnostic::new("IO", &rest[2]))?;
            let request = read_limited(file, &rest[2])?;
            let help = describe_subgraph(&project, &request, *lang)?;
            // Preserve markup as literal text. Suppress terminal control sequences.
            let plain: String = help
                .chars()
                .map(|ch| {
                    if ch.is_control() && !matches!(ch, '\n' | '\t') {
                        '?'
                    } else {
                        ch
                    }
                })
                .collect();
            print!("{plain}");
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("bind-implementation"), Some(path), 5) => {
            let project = read_project(path)?;
            let file = File::open(&rest[3]).map_err(|_| Diagnostic::new("IO", &rest[3]))?;
            let json = onm_core::parse_unique_json(&read_limited(file, &rest[3])?)
                .map_err(|_| Diagnostic::new("JSON", &rest[3]))?;
            let candidates: Vec<onm_core::GraphRef> =
                serde_json::from_value(json).map_err(|_| Diagnostic::new("JSON", &rest[3]))?;
            let updated = onm_core::bind_implementation(&project, &rest[2], &candidates)?;
            let bytes = encode(&updated)?;
            validate_project(&Project::read(&bytes)?)?;
            write_new(&rest[4], &bytes)?;
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("select-implementation"), Some(path), 3) => {
            let project = read_project(path)?;
            let request = File::open(&rest[2]).map_err(|_| Diagnostic::new("IO", &rest[2]))?;
            let chosen = select_definition(&project, &read_limited(request, &rest[2])?)?;
            println!("{}", serde_json::to_string(&chosen).map_err(|_| arg())?);
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("plan-target"), Some(target), 3) => {
            print_target_plan(&read_project(&rest[2])?, target)?;
        }
        (Some("editor-plan"), Some(target), 2) => {
            let bytes = read_limited(std::io::stdin().lock(), "")?;
            print_target_plan(&Project::read(&bytes)?, target)?;
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("resolve-path"), Some(base), 3) => {
            use onm_sdk::project_path::{PathError, resolve_relative};
            use std::path::Path;
            let resolved =
                resolve_relative(Path::new(base), Path::new(&rest[2])).map_err(|error| {
                    Diagnostic::new(
                        "ARGUMENT",
                        match error {
                            PathError::BaseNotAbsolute => "BASE",
                            PathError::NotRelative => "RELATIVE",
                        },
                    )
                })?;
            println!("{}", serde_json::to_string(&resolved).map_err(|_| arg())?);
        }
        #[cfg(not(target_os = "wasi"))]
        (Some("diff"), Some(old), 3) => diff::run(&read_project(old)?, &read_project(&rest[2])?)?,
        #[cfg(not(target_os = "wasi"))]
        (Some("migrate"), Some(source), 3) => {
            let count = migrate(source, &rest[2])?;
            println!("{} {count} B", lang.message("MIGRATED"));
        }
        (Some(command @ ("run" | "check" | "run-region" | "check-region")), Some(first), count) => {
            let path = match command {
                "run-region" | "check-region" => region::select(&rest[1..])?,
                _ if count == 2 => first,
                _ => return Err(arg().into()),
            };
            let p = read_project(path)?;
            if matches!(command, "check" | "check-region") {
                Batch::prepare(&p)?;
                println!("{}", lang.message("VALID"));
            } else {
                let q = materialize(&p, |_| Ok(()))?;
                let r = onm_engine::run_project_detailed(&q, jobs)?;
                if trace {
                    for m in r.trace {
                        eprintln!("[{}] {:?} {} ns", m.level, m.id, m.elapsed.as_nanos());
                    }
                }
                eprintln!("{} {} ns", lang.message("ELAPSED"), r.elapsed.as_nanos());
                write_outputs(&r.outputs)?;
            }
        }
        #[cfg(not(target_os = "wasi"))]
        (Some(action @ ("import" | "export")), Some(target), 4) => {
            convert::files(action, target, &rest[2], &rest[3], *lang)?
        }
        (Some("editor-convert"), Some(action), 3) => convert::worker(action, &rest[2], *lang)?,
        (Some("editor-conflicts"), None, 1) => {
            conflict_layout::worker(std::io::stdin().lock(), *lang)?
        }
        (Some("editor-diff"), None, 1) => diff::worker(std::io::stdin().lock())?,
        (Some("editor-call-history"), None, 1) => {
            debug::view_history(&read_limited(std::io::stdin().lock(), "")?)?
        }
        (Some("editor-debug"), None, 1) => debug::session(*lang)?,
        (Some("editor-run-cancellable"), None, 1) => {
            println!("{}", editor_controlled(std::io::stdin().lock(), *lang)?);
        }
        (
            Some(command @ ("editor-check" | "editor-check-ui" | "editor-run" | "editor-draft")),
            None,
            1,
        ) => {
            let mut bytes = Vec::new();
            std::io::stdin()
                .take((LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| Diagnostic::new("IO", ""))?;
            println!("{}", editor(&bytes, command, *lang)?);
        }
        _ => return Err(arg().into()),
    }
    Ok(())
}
// The worker reads one stderr line at a time alongside @daq progress.
// Debug-quoted IDs prevent newlines in a project from forging new records.
fn render_failure(lang: Lang, failure: &RunFailure) -> String {
    let first = &failure.primary;
    if failure.related.is_empty() {
        // REGION carries one compact serde_json object with escaped line breaks.
        if first.code == "REGION" {
            return format!("[REGION] {} {}\n", lang.message(first.code), first.node);
        }
        return format!(
            "[{}] {} {:?}\n",
            first.code,
            lang.message(first.code),
            first.node
        );
    }
    let (primary, related, omitted) = match lang {
        Lang::Ja => ("主原因", "関連原因", "残りの診断を省略しました"),
        Lang::En => ("Primary", "Related", "Remaining diagnostics omitted"),
    };
    const BUDGET: usize = 64 * 1024;
    let mut output = String::new();
    for (i, diagnostic) in std::iter::once(first).chain(&failure.related).enumerate() {
        let label = if i == 0 { primary } else { related };
        let code = diagnostic.code;
        let id = &diagnostic.node;
        let path = if id.len() > 1024 {
            let mut end = id.len() - 512;
            while !id.is_char_boundary(end) {
                end += 1;
            }
            format!(
                "{}…{}",
                id.chars().take(128).collect::<String>(),
                &id[end..]
            )
        } else {
            id.clone()
        };
        let line = format!("{label} [{code}] {} {path:?}\n", lang.message(code));
        if output.len() + line.len() > BUDGET - 128 {
            output.push_str(&format!("{omitted} ({})\n", 1 + failure.related.len() - i));
            break;
        }
        output.push_str(&line);
    }
    output
}

fn main() -> ExitCode {
    let mut lang = Lang::Ja;
    match app(&mut lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprint!("{}", render_failure(lang, &e));
            ExitCode::from(2)
        }
    }
}

// Displaying the same mask, byte sequence or set on several wires repeats it in the editor
// response. Budget all copies before json! expands each element into a Value.
fn check_editor_outputs<'a>(
    outputs: impl IntoIterator<Item = &'a onm_core::Value>,
) -> Result<(), Diagnostic> {
    let mut remaining = 1_000_000usize;
    for output in outputs {
        let count = match output {
            onm_core::Value::BoolTensor { values, .. } => values.len(),
            onm_core::Value::Bytes { bytes } => bytes.len(),
            onm_core::Value::Set { set } => set.values.len(),
            onm_core::Value::BoolSet { bool_set } => bool_set.len(),
            _ => continue,
        };
        remaining = remaining
            .checked_sub(count)
            .ok_or_else(|| Diagnostic::new("LIMIT", "outputs"))?;
    }
    Ok(())
}

// Separate document framing from worker polls. Never allocate from an unchecked length.
fn editor_controlled(mut input: impl Read, lang: Lang) -> Result<serde_json::Value, RunFailure> {
    let mut header = [0; 4];
    input
        .read_exact(&mut header)
        .map_err(|_| Diagnostic::new("IO", ""))?;
    let size = u32::from_le_bytes(header) as usize;
    if size > LIMIT {
        return Err(Diagnostic::new("LIMIT", "").into());
    }
    let mut bytes = vec![0; size];
    input
        .read_exact(&mut bytes)
        .map_err(|_| Diagnostic::new("IO", ""))?;
    editor_inner(&bytes, "editor-run", lang, Some(&mut input))
}

fn run_controlled(
    project: &Project,
    input: &mut dyn Read,
) -> Result<onm_engine::Report, RunFailure> {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let mut poll = || {
        if cancel.load(Ordering::Acquire) {
            return;
        }
        let mut byte = [0];
        // Latch stop on disconnection or malformed signals as well.
        if input.read_exact(&mut byte).is_err() || byte != [0] {
            cancel.store(true, Ordering::Release);
        }
    };
    poll();
    let mut count = 0;
    onm_engine::run_project_cancellable(project, 1, Arc::clone(&cancel), &mut |_| {
        count += 1;
        if count == 64 {
            count = 0;
            poll();
        }
    })
}

#[test]
fn editor_control_frames() {
    let body = include_bytes!("../../../examples/phase25/warmup.onm");
    let mut frame = (body.len() as u32).to_le_bytes().to_vec();
    frame.extend_from_slice(body);
    let error = |bytes: &[u8]| editor_controlled(bytes, Lang::En).unwrap_err().primary.code;
    assert_eq!(error(&[255; 4]), "LIMIT");
    assert_eq!(error(&frame[..3]), "IO");
    assert_eq!(error(&frame[..10]), "IO");
    assert_eq!(error(&frame), "CANCELLED");
    frame.push(1);
    assert_eq!(error(&frame), "CANCELLED");
    *frame.last_mut().unwrap() = 0;
    frame.extend([0; 8]);
    assert!(editor_controlled(frame.as_slice(), Lang::Ja).is_ok());
}

// Browser transport. Validate the original bytes before JavaScript parses any keys.
fn editor(bytes: &[u8], command: &str, lang: Lang) -> Result<serde_json::Value, RunFailure> {
    editor_inner(bytes, command, lang, None)
}
fn editor_inner(
    bytes: &[u8],
    command: &str,
    lang: Lang,
    control: Option<&mut dyn Read>,
) -> Result<serde_json::Value, RunFailure> {
    use serde_json::json;
    if bytes.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", "").into());
    }
    let project = Project::read(bytes)?;
    if command == "editor-draft" {
        // Incomplete wiring may be saved. Ambiguous identities cannot be edited safely.
        if project.subgraphs.len() > 256 {
            return Err(Diagnostic::new("LIMIT", "").into());
        }
        let mut keys = std::collections::BTreeSet::new();
        for d in &project.subgraphs {
            if !keys.insert(d.key()) {
                return Err(Diagnostic::new("DUPLICATE_GRAPH", &d.id).into());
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
                return Err(Diagnostic::new("LIMIT", "").into());
            }
            let mut ids = std::collections::BTreeSet::new();
            for n in &graph.nodes {
                if n.id.is_empty() || !ids.insert(&n.id) {
                    return Err(Diagnostic::new("DUPLICATE_ID", &n.id).into());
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
    if matches!(command, "editor-check" | "editor-check-ui") {
        if let Err(error) = Batch::prepare(&project) {
            if command == "editor-check-ui" {
                if let Some(issue) = onm_core::arithmetic_wire_issue(&project, &error) {
                    let message = render_failure(lang, &error.into());
                    return Ok(json!({"error": message, "wireIssue": issue}));
                }
            }
            return Err(error.into());
        }
        return Ok(json!({"valid":true}));
    }
    let acquired = materialize(&project, |frame| {
        if cfg!(target_os = "wasi") {
            eprintln!("@daq {}", serde_json::json!(frame));
        }
        Ok(())
    })?;
    let result = match control {
        Some(input) => run_controlled(&acquired, input)?,
        None => onm_engine::run_project_detailed(&acquired, 1)?,
    };
    check_editor_outputs(result.outputs.values())?;
    let trace: Vec<_> = result
        .trace
        .iter()
        .map(|m| json!({"id":m.id,"level":m.level,"ns":m.elapsed.as_nanos()}))
        .collect();
    Ok(json!({"outputs":result.outputs,"ns":result.elapsed.as_nanos(),"trace":trace}))
}

#[test]
fn editor_check_highlights_only_confirmed_arithmetic_inputs() {
    use serde_json::json;
    let graph = |op: &str, a, b| {
        json!({"nodes":[
            {"id":"左","op":{"constant":a}},
            {"id":"右","op":{"constant":b}},
            {"id":"演算","op":op,"inputs":["左","右"]}
        ]})
    };
    let valid = graph(
        "add",
        json!({"dtype":"i16","value":"1"}),
        json!({"dtype":"u16","value":"2"}),
    );
    let bytes = |graph| {
        serde_json::to_vec(&json!({"schema_version":2,"graph":graph,"subgraphs":[],"layout":{}}))
            .unwrap()
    };
    assert_eq!(
        editor(&bytes(valid.clone()), "editor-check-ui", Lang::En).unwrap(),
        json!({"valid":true})
    );
    let bad = graph("add", json!(1), json!("private value"));
    for lang in [Lang::Ja, Lang::En] {
        let input = bytes(bad.clone());
        let failure = editor(&input, "editor-check", lang).unwrap_err();
        assert_eq!(failure.primary, Diagnostic::new("TYPE", "演算"));
        let result = editor(&input, "editor-check-ui", lang).unwrap();
        assert_eq!(result["error"], render_failure(lang, &failure));
        assert_eq!(
            result["wireIssue"],
            json!({
                "graph":null, "target":"演算", "code":"TYPE", "invalid_indices":[1],
                "inputs":[{"source":"左","index":0,"actual":"number"},{"source":"右","index":1,"actual":"text"}]
            })
        );
    }
    for (graph, code, slots) in [
        (graph("subtract", json!(true), json!(2)), "TYPE", json!([0])),
        (
            graph("multiply", json!([1]), json!(false)),
            "TYPE",
            json!([0, 1]),
        ),
        (
            graph(
                "add",
                json!({"dtype":"i64","value":"1"}),
                json!({"dtype":"u64","value":"2"}),
            ),
            "PROMOTION",
            json!([0, 1]),
        ),
    ] {
        let result = editor(&bytes(graph), "editor-check-ui", Lang::Ja).unwrap();
        assert_eq!(result["wireIssue"]["code"], code);
        assert_eq!(result["wireIssue"]["invalid_indices"], slots);
    }
    let nested = json!({"schema_version":2,"graph":bad,"layout":{},"subgraphs":[
        {"id":"計測","version":1,"graph":valid,"output":"演算"},
        {"id":"計測","version":2,"graph":bad,"output":"演算"}
    ]});
    let result = editor(
        &serde_json::to_vec(&nested).unwrap(),
        "editor-check-ui",
        Lang::Ja,
    )
    .unwrap();
    assert_eq!(
        result["wireIssue"]["graph"],
        json!({"id":"計測","version":2})
    );
    for graph in [
        graph("concat", json!(1), json!(2)),
        json!({"nodes":[{"id":"x","op":"add"}]}),
    ] {
        let input = bytes(graph);
        assert_eq!(
            editor(&input, "editor-check-ui", Lang::Ja)
                .unwrap_err()
                .primary,
            editor(&input, "editor-check", Lang::Ja)
                .unwrap_err()
                .primary
        );
    }
}

#[test]
fn editor_counts_repeated_masks_before_json_expansion() {
    use onm_core::Value;
    let mask = Value::BoolTensor {
        shape: vec!["500000".into()],
        values: vec![true; 500_000],
    };
    let one = Value::BoolTensor {
        shape: vec!["1".into()],
        values: vec![false],
    };
    check_editor_outputs([&mask, &Value::Bool(true), &mask]).unwrap();
    let bytes = Value::Bytes {
        bytes: vec![255; 500_000],
    };
    check_editor_outputs([&bytes, &mask]).unwrap();
    assert_eq!(
        check_editor_outputs([&bytes, &bytes, &one])
            .unwrap_err()
            .code,
        "LIMIT"
    );
    let integers = Value::Set {
        set: onm_core::Vector {
            dtype: onm_core::Kind::I32,
            values: vec!["-1".into(), "2".into()],
        },
    };
    let flags = Value::BoolSet {
        bool_set: vec![false, true],
    };
    for set in [&integers, &flags] {
        check_editor_outputs(std::iter::repeat_n(set, 500_000)).unwrap();
        assert_eq!(
            check_editor_outputs([&mask, &bytes, set]).unwrap_err().code,
            "LIMIT"
        );
    }
    let issue = check_editor_outputs([&mask, &mask, &one]).unwrap_err();
    assert_eq!((issue.code, issue.node.as_str()), ("LIMIT", "outputs"));
}

#[test]
fn bounded_v2_encoding_counts_the_final_newline() {
    let project = Project::read(include_bytes!("../../../examples/bilingual.onm")).unwrap();
    let pretty = project.to_v2_bytes().unwrap();
    assert_eq!(
        project.to_v2_bytes_with_limit(pretty.len()).unwrap(),
        pretty
    );
    let compact = project.to_v2_bytes_with_limit(pretty.len() - 1).unwrap();
    assert_eq!(
        project.to_v2_bytes_with_limit(compact.len()).unwrap(),
        compact
    );
    assert_eq!(
        project
            .to_v2_bytes_with_limit(compact.len() - 1)
            .unwrap_err()
            .code,
        "LIMIT"
    );
}

#[test]
fn editor_draft_compacts_large_masks_and_keeps_canonical_order() {
    let mut input = String::from(
        r#"{"schema_version":2,"graph":{"nodes":[{"id":"z","op":{"bool_tensor":{"shape":["1000000"],"values":[true"#,
    );
    input.push_str(&",true".repeat(999_999));
    input.push_str(
        r#"]}}},{"id":"a","op":"bool_all","inputs":["z"]}]},"subgraphs":[],"layout":{}}"#,
    );
    let draft = editor(input.as_bytes(), "editor-draft", Lang::En).unwrap();
    assert!(draft["issue"].is_null());
    let document = draft["document"].as_str().unwrap();
    assert!(document.len() <= LIMIT && document.ends_with('\n'));
    let canonical = Project::read(document.as_bytes()).unwrap();
    assert_eq!(canonical.graph.nodes[0].id, "a");
    assert!(
        matches!(&canonical.graph.nodes[1].op, onm_core::Op::BoolTensor { values, .. } if values.len() == 1_000_000 && values.iter().all(|&v| v))
    );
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
        editor(&[255], "editor-check", Lang::Ja)
            .unwrap_err()
            .primary
            .code,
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
            .primary
            .code,
        "DUPLICATE_ID"
    );
}

#[test]
fn large_failure_reports_keep_the_primary_and_count_omitted_rows() {
    let mut failure = RunFailure::from(Diagnostic::new("DIV_ZERO", "first"));
    failure.related = vec![Diagnostic::new("DIV_ZERO", &"測定".repeat(500)); 1000];
    let report = render_failure(Lang::En, &failure);
    assert!(report.len() <= 64 * 1024);
    assert!(report.starts_with("Primary [DIV_ZERO] Division by zero. \"first\"\n"));
    let rendered = report.lines().filter(|s| s.starts_with("Related ")).count();
    assert!(rendered > 0);
    assert!(report.ends_with(&format!(
        "Remaining diagnostics omitted ({})\n",
        1000 - rendered
    )));
}
