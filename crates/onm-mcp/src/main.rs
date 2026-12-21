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
        history: Default::default(),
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
        for name in ["onm_run", "onm_apply", "onm_undo", "onm_validate"] {
            assert_eq!(
                s.call(name, json!({"revision":0})).unwrap_err()["code"],
                "CANCELLED"
            );
        }
        assert_eq!(s.revision, 0);
        assert!(onm_core::parse_unique_json(br#"{"args":{"id":"x","id":"y"}}"#).is_err());
    }

    #[test]
    fn inspect_filters_positions_and_requires_edit_for_undo() {
        let mut s = session("--read").unwrap();
        s.project.layout.insert(
            "onm3".into(),
            json!({
                "main":{
                    "gain":{"x":-0.5,"y":3,"other":"private"},
                    "offset":{"x":"private","y":5},
                    "sample":{"x":7},
                    "deleted":{"x":1,"y":2}
                },
                "deleted":{"gain":{"x":123,"y":456}}
            }),
        );
        let view = s.call("onm_inspect", json!({})).unwrap();
        assert!(view.get("positions").is_none());
        assert!(s.call("onm_positions", json!({"revision":0})).is_err());
        assert!(!view.to_string().contains("private"));
        assert!(!s.tools().iter().any(|d| d["name"] == "onm_undo"));
        assert_eq!(
            s.call("onm_undo", json!({"revision":0})).unwrap_err()["code"],
            "DENIED"
        );
    }

    #[test]
    fn positions_exclude_metadata_and_inspection_omits_acquisition_plans() {
        let mut s = session("--read --edit").unwrap();
        s.project.layout.insert(
            "onm3".into(),
            json!({"main":{
              "gain":{"x":-0.5,"y":3,"other":"private"},
              "offset":{"x":"private","y":5},"deleted":{"x":0,"y":1}
            }}),
        );
        let view = s.call("onm_positions", json!({"revision":0})).unwrap();
        assert_eq!(view["positions"], json!({"main":{"gain":{"x":-0.5,"y":3}}}));
        s.project.graph.nodes[0].op = onm_core::Op::Acquire {
            plan: json!({"private":42}),
            channel: 2,
        };
        let inspection = s.call("onm_inspect", json!({})).unwrap();
        assert!(!inspection.to_string().contains("private"));
        assert_eq!(
            inspection["graph"]["nodes"][0]["op"]["acquire"],
            json!({"channel":2})
        );
    }

    #[test]
    fn undo_restores_one_committed_batch_without_restoring_run_grant() {
        let mut s = session("--edit --run-revision 0").unwrap();
        s.project.layout.insert(
            "onm3".into(),
            json!({"main":{"gain":{"x":2,"y":3,"other":"keep"}}}),
        );
        let original = s.project.clone();
        let batch = json!({"revision":0,"changes":[
            {"op":"move","id":"gain","dx":7,"dy":-2},
            {"op":"set_label","id":"gain","label":"測定開始"}
        ]});
        s.call("onm_preview", batch.clone()).unwrap();
        assert_eq!(
            s.call("onm_undo", json!({"revision":0})).unwrap(),
            json!({"revision":0,"undone":false})
        );
        s.call("onm_apply", batch).unwrap();
        let moved = s.project.clone();
        assert_eq!(moved.layout["onm3"]["main"]["gain"]["x"], 9);
        assert_eq!(
            s.call("onm_undo", json!({"revision":0})).unwrap_err()["code"],
            "CONFLICT"
        );
        assert!(
            s.call(
                "onm_apply",
                json!({"revision":1,"changes":[{"op":"remove","id":"missing"}]})
            )
            .is_err()
        );
        s.call(
            "onm_apply",
            json!({"revision":1,"changes":[{"op":"move","id":"gain","dx":1,"dy":1}]}),
        )
        .unwrap();
        assert_eq!(
            s.call("onm_undo", json!({"revision":2})).unwrap(),
            json!({"revision":3,"undone":true})
        );
        assert_eq!(s.project, moved);
        s.cancel.store(true, Ordering::Relaxed);
        assert_eq!(
            s.call("onm_undo", json!({"revision":3})).unwrap_err()["code"],
            "CANCELLED"
        );
        s.cancel.store(false, Ordering::Relaxed);
        assert_eq!(
            s.call("onm_undo", json!({"revision":3})).unwrap(),
            json!({"revision":4,"undone":true})
        );
        assert_eq!(s.project, original);
        assert_eq!(
            s.call("onm_run", json!({"revision":4})).unwrap_err()["code"],
            "DENIED"
        );
        assert_eq!(
            s.call("onm_undo", json!({"revision":4})).unwrap(),
            json!({"revision":4,"undone":false})
        );
        assert!(
            s.call("onm_undo", json!({"revision":4,"path":"no"}))
                .is_err()
        );
    }
    #[test]
    fn undo_evicts_the_oldest_batch_without_resetting_the_revision() {
        let mut s = session("--edit").unwrap();
        for revision in 0..65 {
            s.call(
                "onm_apply",
                json!({"revision":revision,"changes":[
                    {"op":"set_label","id":"gain","label":format!("利得{revision}")}
                ]}),
            )
            .unwrap();
        }
        assert_eq!(s.history.len(), 64);
        for revision in 65..129 {
            let result = s.call("onm_undo", json!({"revision":revision})).unwrap();
            assert_eq!(result["undone"], true);
        }
        assert_eq!(
            s.call("onm_undo", json!({"revision":129})).unwrap(),
            json!({"undone":false,"revision":129})
        );
        let graph = json!(s.project.graph);
        assert!(
            graph["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|n| n["id"] == "gain" && n["label"] == "利得0")
        );
    }
    #[test]
    fn preview_and_undo_do_not_migrate_a_v1_source() {
        let mut s = session("--edit").unwrap();
        let old = s.project.clone();
        assert_eq!(old.schema_version, 1);
        let patch = json!({"revision":0,"changes":[
            {"op":"add","node":{"id":"追加バイト","op":{"constant":{"dtype":"u8","values":["65"]}}}},
            {"op":"add","node":{"id":"復号","op":"utf8_decode","inputs":["追加バイト"]}}
        ]});
        s.call("onm_preview", patch.clone()).unwrap();
        assert_eq!(s.project, old);
        s.call("onm_apply", patch).unwrap();
        assert_eq!(s.project.schema_version, 2);
        let bytes = s.project.to_v2_bytes().unwrap();
        let reopened = onm_core::Project::read(&bytes).unwrap();
        onm_core::validate_project(&reopened).unwrap();
        s.call("onm_undo", json!({"revision":1})).unwrap();
        assert_eq!(s.project, old);
    }
}
