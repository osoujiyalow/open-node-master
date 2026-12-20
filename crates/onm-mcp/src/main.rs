//! One local stdio session owns one in-memory project and immutable grants.
#![forbid(unsafe_code)]
mod patch;
mod protocol;
mod session;
use onm_core::{Project, i18n::Lang};
use session::Session;
use std::{
    collections::HashSet,
    env,
    fs::File,
    io::Read,
    process::ExitCode,
    time::{Duration, Instant},
};

const LIMIT: usize = 8 * 1024 * 1024;
const USAGE: &str = "onm-mcp --project FILE [--read] [--edit [--output NEW.onm]] [--run-revision 0] [--ttl-seconds 1..3600] [--lang ja|en]";

fn start(mut args: impl Iterator<Item = String>) -> Result<Session, ()> {
    let mut seen = HashSet::new();
    let mut file = None;
    let mut output = None;
    let mut ttl = 300u64;
    let mut lang = Lang::En;
    while let Some(flag) = args.next() {
        if !seen.insert(flag.clone()) {
            return Err(());
        }
        let mut next = || {
            args.next()
                .filter(|s| !s.is_empty() && !s.starts_with("--"))
                .ok_or(())
        };
        match flag.as_str() {
            "--project" => file = Some(next()?),
            "--output" => output = Some(next()?.into()),
            "--read" | "--edit" => (),
            "--run-revision" if next()? == "0" => (),
            "--ttl-seconds" => ttl = next()?.parse().map_err(|_| ())?,
            "--lang" => {
                lang = match next()?.as_str() {
                    "ja" => Lang::Ja,
                    "en" => Lang::En,
                    _ => return Err(()),
                }
            }
            _ => return Err(()),
        }
    }
    if !(1..=3600).contains(&ttl) || output.is_some() && !seen.contains("--edit") {
        return Err(());
    }
    let input = File::open(file.ok_or(())?).map_err(|_| ())?;
    if !input.metadata().map_err(|_| ())?.is_file() {
        return Err(());
    }
    let mut bytes = Vec::new();
    input
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    if bytes.len() > LIMIT {
        return Err(());
    }
    Ok(Session {
        project: Project::read(&bytes).map_err(|_| ())?,
        revision: 0,
        lang,
        read: seen.contains("--read"),
        edit: seen.contains("--edit"),
        run: seen.contains("--run-revision"),
        output,
        deadline: Instant::now() + Duration::from_secs(ttl),
        cancel: Default::default(),
    })
}
fn main() -> ExitCode {
    let Ok(args) = env::args_os()
        .skip(1)
        .map(|s| s.into_string())
        .collect::<Result<Vec<_>, _>>()
    else {
        return ExitCode::FAILURE;
    };
    if args == ["--help"] {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match start(args.into_iter()) {
        Ok(session) => {
            protocol::serve(session);
            ExitCode::SUCCESS
        }
        Err(()) => {
            eprintln!("引数またはファイルが無効です / Invalid arguments or project\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::Backend;
    use serde_json::json;
    use std::sync::atomic::Ordering;

    fn session(extra: &str) -> Result<Session, ()> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/bilingual.onm");
        start(
            ["--project", path]
                .into_iter()
                .chain(extra.split_whitespace())
                .map(str::to_owned),
        )
    }
    #[test]
    fn immutable_grants() {
        for bad in [
            "--run-revision 1",
            "--output x",
            "--ttl-seconds 3601",
            "--ttl-seconds 0",
            "--lang zh",
            "--edit --edit",
            "--device",
        ] {
            assert!(session(bad).is_err(), "{bad}");
        }
        assert!(session("").unwrap().tools().is_empty());
    }
    #[test]
    fn secrets_and_cancellation() {
        let mut s = session("--read --edit --run-revision 0 --lang ja").unwrap();
        let data = s.call("onm_inspect", json!({})).unwrap();
        assert!(!data.to_string().contains("測定開始"));
        assert!(!data.to_string().contains("Calibrate"));
        s.cancel.store(true, Ordering::Relaxed);
        for name in ["onm_run", "onm_apply", "onm_validate"] {
            assert_eq!(
                s.call(name, json!({"revision":0})).unwrap_err()["code"],
                "CANCELLED"
            );
        }
        assert_eq!(s.revision, 0);
        assert!(onm_core::parse_unique_json(br#"{"args":{"id":"x","id":"y"}}"#).is_err());
    }
}
