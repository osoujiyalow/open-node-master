//! Bilingual command line for inspecting and running pure ONM graphs.
#![forbid(unsafe_code)]
mod i18n;
use i18n::Lang;
use onm_core::{Diagnostic, Project, validate_project};
use std::{env, fs::File, io::Read, process::ExitCode};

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
                "{} · Phase 3\nonm-cli [--lang ja|en] [--jobs 1..64] [--trace] check FILE | run FILE | search QUERY",
                onm_core::DISPLAY_NAME
            );
            println!(
                "{}",
                match lang {
                    Lang::Ja =>
                        "check 検証のみ / run 実行 / search ノード検索 / --trace 各ノードの実測時間",
                    Lang::En =>
                        "check validates only / run executes / search finds nodes / --trace prints node timings",
                }
            );
        }
        (Some("--version" | "-V"), None, _) => {
            println!("{} {}", onm_core::DISPLAY_NAME, onm_core::VERSION)
        }
        (Some("search"), Some(q), 2) => {
            for hit in lang.search(q) {
                println!("{hit}")
            }
        }
        (Some(command @ ("run" | "check")), Some(path), 2) => {
            const LIMIT: u64 = 8 * 1024 * 1024;
            let mut bytes = Vec::new();
            File::open(path)
                .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes))
                .map_err(|_| Diagnostic::new("IO", ""))?;
            if bytes.len() as u64 > LIMIT {
                return Err(Diagnostic::new("LIMIT", ""));
            }
            let p = Project::read(&bytes)?;
            if command == "check" {
                validate_project(&p)?;
                println!("{}", lang.message("VALID"));
            } else {
                let r = onm_engine::run_project(&p, jobs)?;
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
        (Some(command @ ("editor-check" | "editor-run")), None, 1) => {
            let mut bytes = Vec::new();
            std::io::stdin()
                .take(8 * 1024 * 1024 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| Diagnostic::new("IO", ""))?;
            println!("{}", editor(&bytes, command == "editor-run")?);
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
fn editor(bytes: &[u8], run: bool) -> Result<serde_json::Value, Diagnostic> {
    use serde_json::json;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    let project = Project::read(bytes)?;
    if !run {
        validate_project(&project)?;
        return Ok(json!({"valid":true}));
    }
    let result = onm_engine::run_project(&project, 1)?;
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
        editor(input, false).unwrap(),
        serde_json::json!({"valid":true})
    );
    let result = editor(input, true).unwrap();
    assert_eq!(result["outputs"]["show_value"], 42.0);
    assert_eq!(result["trace"].as_array().unwrap().len(), 11);
    assert_eq!(editor(&[255], false).unwrap_err().code, "UTF8");
}
