use onm_core::{Diagnostic, Project, Value};
use onm_engine::{Report, run_project};

fn counted(limit: u32, threshold: u32, setting: Option<bool>) -> String {
    let option = setting
        .map(|b| format!(r#","early_exit":{b}"#))
        .unwrap_or_default();
    r#"{
      "schema_version":2,"layout":{},
      "graph":{"nodes":[
        {"id":"limit","op":{"constant":LIMIT}},
        {"id":"seed","op":{"constant":10}},
        {"id":"loop","op":{"for_loop":{"body":{"id":"step","version":1}OPTION}},"inputs":["limit","seed"]},
        {"id":"series","op":"history","inputs":["loop"]},
        {"id":"history","op":"display","inputs":["series"]},
        {"id":"final","op":"display","inputs":["loop"]},
        {"id":"completed","op":"iterations","inputs":["loop"]},
        {"id":"actual","op":"display","inputs":["completed"]}
      ]},
      "subgraphs":[{"id":"step","version":1,"output":"next","stop":"done","graph":{"nodes":[
        {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
        {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"one","op":{"constant":1}},
        {"id":"threshold","op":{"constant":THRESHOLD}},
        {"id":"next","op":"add","inputs":["state","one"]},
        {"id":"done","op":"greater","inputs":["next","threshold"]}
      ]}}]
    }"#.replace("LIMIT",&limit.to_string()).replace("OPTION",&option).replace("THRESHOLD",&threshold.to_string())
}

fn execute(src: &str) -> Result<Report, Diagnostic> {
    run_project(&Project::read(src.as_bytes())?, 1)
}

#[test]
fn completed_includes_stop_iteration_and_matches_history() {
    for (limit, threshold, setting, expected) in [
        (0, 0, Some(true), 0),
        (5, 10, Some(true), 1),
        (5, 12, Some(true), 3),
        (5, 14, Some(true), 5),
        (5, 20, Some(true), 5),
        (5, 10, Some(false), 5),
        (5, 10, None, 5),
    ] {
        let p = Project::read(counted(limit, threshold, setting).as_bytes()).unwrap();
        let saved = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
        for jobs in [1, 4] {
            let r = run_project(&saved, jobs).unwrap();
            assert_eq!(r.outputs["actual"], Value::Number(f64::from(expected)));
            assert_eq!(r.outputs["final"], Value::Number(f64::from(10 + expected)));
            assert_eq!(
                r.outputs["history"],
                Value::Array((1..=expected).map(|i| f64::from(10 + i)).collect())
            );
            assert_eq!(
                r.trace
                    .iter()
                    .filter(|m| m.id.ends_with("/step@1/next"))
                    .count(),
                expected as usize
            );
        }
    }
}

#[test]
fn enabled_requires_boolean_stop_even_for_zero_trips() {
    let src = counted(0, 10, Some(true));
    let missing = src.replace(r#","stop":"done""#, "");
    assert_eq!(
        execute(&missing).unwrap_err(),
        Diagnostic::new("STOP", "loop")
    );
    for invalid in ["next", "missing"] {
        let bad = src.replace(r#""stop":"done""#, &format!(r#""stop":"{invalid}""#));
        assert_eq!(execute(&bad).unwrap_err().code, "STOP");
    }
    let disabled = missing.replace("true", "false");
    assert_eq!(
        execute(&disabled).unwrap().outputs["actual"],
        Value::Number(0.)
    );
}

#[test]
fn iterations_requires_one_direct_for_input() {
    let src = counted(2, 10, None);
    for (args, code) in [
        (r#"["seed"]"#, "ITERATIONS"),
        (r#"["series"]"#, "ITERATIONS"),
        ("[]", "ARITY"),
        (r#"["loop","seed"]"#, "ARITY"),
    ] {
        let bad = src.replace(
            r#""iterations","inputs":["loop"]"#,
            &format!(r#""iterations","inputs":{args}"#),
        );
        assert_eq!(
            execute(&bad).unwrap_err(),
            Diagnostic::new(code, "completed")
        );
    }
}

fn no_counter(src: &str) -> String {
    src.replace(
        r#",
        {"id":"completed","op":"iterations","inputs":["loop"]},
        {"id":"actual","op":"display","inputs":["completed"]}"#,
        "",
    )
}

#[test]
fn legacy_for_ignores_stop_and_rejects_v2_extensions() {
    let v1 = |setting| {
        counted(3, 10, setting)
            .replace(r#""schema_version":2,"layout":{}"#, r#""schema_version":1"#)
    };
    let old = no_counter(&v1(None));
    assert_eq!(execute(&old).unwrap().outputs["final"], Value::Number(13.));
    assert_eq!(
        execute(&v1(None)).unwrap_err(),
        Diagnostic::new("VERSION", "completed")
    );
    for setting in [true, false] {
        assert_eq!(
            execute(&no_counter(&v1(Some(setting)))).unwrap_err(),
            Diagnostic::new("VERSION", "loop")
        );
    }
}

#[test]
fn while_still_requires_stop_before_exhaustion() {
    let make = |threshold| {
        no_counter(&counted(3, threshold, None))
            .replace(
                r#""for_loop":{"body""#,
                r#""while_loop":{"max_iterations":3,"body""#,
            )
            .replace(r#"["limit","seed"]"#, r#"["seed"]"#)
            .replace(
                r#"{"id":"series","op":"history","inputs":["loop"]},
        {"id":"history","op":"display","inputs":["series"]},"#,
                "",
            )
    };
    assert_eq!(
        execute(&make(10)).unwrap().outputs["final"],
        Value::Number(11.)
    );
    assert_eq!(
        execute(&make(13)).unwrap_err(),
        Diagnostic::new("ITERATION_LIMIT", "loop")
    );
}

#[test]
fn boolean_state_has_numeric_count_without_history() {
    let src = r#"{"schema_version":2,"layout":{},"graph":{"nodes":[
      {"id":"limit","op":{"constant":5}},
      {"id":"seed","op":{"constant":false}},
      {"id":"loop","op":{"for_loop":{"body":{"id":"flip","version":1},"early_exit":true}},"inputs":["limit","seed"]},
      {"id":"completed","op":"iterations","inputs":["loop"]},
      {"id":"actual","op":"display","inputs":["completed"]},
      {"id":"final","op":"display","inputs":["loop"]}
    ]},"subgraphs":[{"id":"flip","version":1,"output":"next","stop":"next","graph":{"nodes":[
      {"id":"state","op":{"param":{"index":0,"ty":"bool"}}},
      {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
      {"id":"next","op":"bool_not","inputs":["state"]}
    ]}}]}"#;
    let r = execute(src).unwrap();
    assert_eq!(r.outputs["actual"], Value::Number(1.));
    assert_eq!(r.outputs["final"], Value::Bool(true));
}

fn nested(outer: u32, inner: u32, history: bool) -> Project {
    let count = if history {
        r#"{"id":"states","op":"history","inputs":["inner"]},
           {"id":"count","op":"size","inputs":["states"]}"#
    } else {
        r#"{"id":"count","op":"iterations","inputs":["inner"]}"#
    };
    let src = r#"{"schema_version":2,"layout":{},"graph":{"nodes":[
      {"id":"limit","op":{"constant":OUTER}},
      {"id":"seed","op":{"constant":0}},
      {"id":"outer","op":{"for_loop":{"body":{"id":"run","version":1}}},"inputs":["limit","seed"]},
      {"id":"completed","op":"iterations","inputs":["outer"]},
      {"id":"actual","op":"display","inputs":["completed"]},
      {"id":"counts","op":"history","inputs":["outer"]},
      {"id":"inner_counts","op":"display","inputs":["counts"]}
    ]},"subgraphs":[
      {"id":"run","version":1,"output":"count","graph":{"nodes":[
        {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
        {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"max","op":{"constant":INNER}},
        {"id":"zero","op":{"constant":0}},
        {"id":"inner","op":{"for_loop":{"body":{"id":"inc","version":1},"early_exit":true}},"inputs":["max","zero","THRESHOLD"]},
        COUNT
      ]}},
      {"id":"inc","version":1,"output":"next","stop":"done","graph":{"nodes":[
        {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
        {"id":"j","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"threshold","op":{"param":{"index":2,"ty":"number"}}},
        {"id":"one","op":{"constant":1}},
        {"id":"next","op":"add","inputs":["state","one"]},
        {"id":"done","op":"greater","inputs":["next","threshold"]}
      ]}}
    ]}"#
    .replace("OUTER",&outer.to_string())
    .replace("INNER",&inner.to_string())
    .replace("THRESHOLD",if history { "zero" } else { "i" })
    .replace("COUNT",count);
    Project::read(src.as_bytes()).unwrap()
}

#[test]
fn nested_counts_are_local_to_each_invocation() {
    // Inner loop stops when its one-based count exceeds the outer index.
    let p = nested(3, 5, false);
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(r.outputs["actual"], Value::Number(3.));
        assert_eq!(r.outputs["inner_counts"], Value::Array(vec![1., 2., 3.]));
    }
}

#[test]
fn early_exit_history_charges_only_completed_inner_iterations() {
    // Reserving the full cap 100 times would charge 80 MB against 64 MiB.
    // Each inner call instead stops after one increment and returns its history size.
    let p = nested(100, 100_000, true);
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(r.outputs["actual"], Value::Number(100.));
        assert_eq!(r.outputs["inner_counts"], Value::Array(vec![1.; 100]));
    }
}
