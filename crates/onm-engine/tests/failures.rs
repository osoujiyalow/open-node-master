//! The detailed API collects independent failures and cleanup failures.
//! The legacy API still returns the scheduler's original first diagnostic.
use onm_core::{Diagnostic, Op, Project, Value};
use onm_engine::{run_project, run_project_detailed};

fn division(node: &str) -> Diagnostic {
    Diagnostic::new("DIV_ZERO", node)
}

#[test]
fn pure_failures_survive_save_reload_and_worker_count_changes() {
    let project = Project::read(
        br#"{"schema_version":1,"graph":{"nodes":[
            {"id":"zero","op":{"constant":0}},
            {"id":"z","op":"divide","inputs":["zero","zero"]},
            {"id":"ok","op":"add","inputs":["zero","zero"]},
            {"id":"c","op":"divide","inputs":["zero","zero"]},
            {"id":"a","op":"divide","inputs":["zero","zero"]},
            {"id":"later","op":"divide","inputs":["ok","zero"]}
        ]}}"#,
    )
    .unwrap();
    let saved = Project::read(&project.to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 2, 4] {
        let error = run_project_detailed(&project, jobs).unwrap_err();
        assert_eq!(error, run_project_detailed(&saved, jobs).unwrap_err());
        assert_eq!(error.primary, division("a"));
        assert_eq!(error.related, [division("c"), division("z")]);
        assert_eq!(run_project(&project, jobs).unwrap_err(), division("a"));
    }
}

fn sequence() -> Project {
    Project::read(
        r#"{
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"start","op":{"constant":0}},
            {"id":"run","op":{"sequence":{
                "steps":[{"id":"step","version":1},{"id":"skipped","version":1}],
                "cleanup":{"id":"終了","version":1}
            }},"inputs":["start"]}
        ]},
        "subgraphs":[
            {"id":"step","version":1,"output":"div","graph":{"nodes":[
                {"id":"arg","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"div","op":"divide","inputs":["arg","arg"]}
            ]}},
            {"id":"終了","version":1,"output":"div","graph":{"nodes":[
                {"id":"arg","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"div","op":"divide","inputs":["arg","arg"]}
            ]}},
            {"id":"skipped","version":1,"output":"div","graph":{"nodes":[
                {"id":"arg","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"div","op":"divide","inputs":["arg","arg"]}
            ]}}
        ]
    }"#
        .as_bytes(),
    )
    .unwrap()
}

#[test]
fn cleanup_failure_preserves_primary_and_skips_unreached_steps() {
    let project = sequence();
    for jobs in [1, 4] {
        let error = run_project_detailed(&project, jobs).unwrap_err();
        assert_eq!(error.primary, division("run[0]/step@1/div"));
        assert_eq!(error.related, [division("run[cleanup]/終了@1/div")]);
        assert_eq!(run_project(&project, jobs).unwrap_err(), error.primary);
    }
}

#[test]
fn cleanup_is_primary_after_successful_steps() {
    let mut project = sequence();
    // The first step returns one, so the second succeeds. Cleanup still
    // receives the original zero, not the last successful step's output.
    let step = &mut project.subgraphs[0].graph.nodes[1];
    step.op = Op::Constant(Value::Number(1.));
    step.inputs.clear();
    let error = run_project_detailed(&project, 1).unwrap_err();
    assert_eq!(error.primary, division("run[cleanup]/終了@1/div"));
    assert!(error.related.is_empty());
    assert_eq!(run_project(&project, 1).unwrap_err(), error.primary);
}

fn nested(project: &mut Project, as_cleanup: bool) {
    let mut inner = project.subgraphs[0].clone();
    inner.id = "inner".into();
    let node = &mut inner.graph.nodes[1];
    node.op = project.graph.nodes[1].op.clone();
    node.inputs.truncate(1);
    let Op::Sequence { steps, cleanup } = &mut project.graph.nodes[1].op else {
        unreachable!()
    };
    let key = inner.key();
    if as_cleanup {
        *cleanup = Some(key);
    } else {
        steps[0] = key;
    }
    project.subgraphs.push(inner);
}

#[test]
fn nested_step_failures_are_reported_before_outer_cleanup() {
    let mut project = sequence();
    nested(&mut project, false);
    let error = run_project_detailed(&project, 4).unwrap_err();
    assert_eq!(error.primary, division("run[0]/inner@1/div[0]/step@1/div"));
    assert_eq!(
        error.related,
        [
            division("run[0]/inner@1/div[cleanup]/終了@1/div"),
            division("run[cleanup]/終了@1/div")
        ]
    );
}

#[test]
fn nested_cleanup_reports_its_own_failure_before_its_cleanup() {
    let mut project = sequence();
    nested(&mut project, true);
    let error = run_project_detailed(&project, 1).unwrap_err();
    assert_eq!(error.primary, division("run[0]/step@1/div"));
    assert_eq!(
        error.related,
        [
            division("run[cleanup]/inner@1/div[0]/step@1/div"),
            division("run[cleanup]/inner@1/div[cleanup]/終了@1/div")
        ]
    );
}

#[test]
fn nested_pure_levels_keep_full_paths_and_group_cleanup_failures_last() {
    let mut project = sequence();
    nested(&mut project, false);
    for def in &mut project.subgraphs[..2] {
        let mut another = def.graph.nodes[1].clone();
        another.id = "z".into();
        def.graph.nodes.push(another);
    }
    for jobs in [1, 4] {
        let error = run_project_detailed(&project, jobs).unwrap_err();
        assert_eq!(error.primary, division("run[0]/inner@1/div[0]/step@1/div"));
        assert_eq!(
            error.related,
            [
                division("run[0]/inner@1/div[0]/step@1/z"),
                division("run[0]/inner@1/div[cleanup]/終了@1/div"),
                division("run[0]/inner@1/div[cleanup]/終了@1/z"),
                division("run[cleanup]/終了@1/div"),
                division("run[cleanup]/終了@1/z")
            ]
        );
    }
}
