use onm_core::{Project, Value};
use onm_engine::run_project;

fn counted(count: f64) -> Project {
    let json = r#"{
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"count","op":{"constant":COUNT}},
            {"id":"seed","op":{"constant":10}},
            {"id":"factor","op":{"constant":2}},
            {"id":"iterate","op":{"for_loop":{"body":{"id":"step","version":1}}},
             "inputs":["count","seed","factor"]},
            {"id":"states","op":"history","inputs":["iterate"]},
            {"id":"final","op":"display","inputs":["iterate"]},
            {"id":"history","op":"display","inputs":["states"]}
        ]},
        "subgraphs":[{"id":"step","version":1,"output":"next_state","graph":{"nodes":[
            {"id":"factor","op":{"param":{"index":2,"ty":"number"}}},
            {"id":"index","op":{"param":{"index":1,"ty":"number"}}},
            {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
            {"id":"scaled","op":"multiply","inputs":["state","factor"]},
            {"id":"next_state","op":"add","inputs":["scaled","index"]}
        ]}}]
    }"#
    .replace("COUNT", &count.to_string());
    Project::read(json.as_bytes()).unwrap()
}

#[test]
fn for_loop_threads_state_and_records_only_completed_iterations() {
    let project = counted(3.0);
    for jobs in [1, 4] {
        let report = run_project(&project, jobs).unwrap();
        // s[i + 1] = 2 * s[i] + i, with the initial value excluded from history.
        assert_eq!(report.outputs["final"], Value::Number(84.0));
        assert_eq!(
            report.outputs["history"],
            Value::Array(vec![20.0, 41.0, 84.0])
        );
        assert_eq!(
            report
                .trace
                .iter()
                .filter(|m| m.id.contains("next_state"))
                .count(),
            3
        );
    }
}

#[test]
fn zero_count_skips_the_body_and_returns_the_seed() {
    let report = run_project(&counted(0.0), 2).unwrap();
    assert_eq!(report.outputs["final"], Value::Number(10.0));
    assert_eq!(report.outputs["history"], Value::Array(vec![]));
    assert!(!report.trace.iter().any(|m| m.id.contains("next_state")));
}

#[test]
fn invalid_counts_are_not_rounded_or_clamped() {
    for count in [-1.0, 1.5, 100_001.0] {
        let error = run_project(&counted(count), 1).unwrap_err();
        assert_eq!(error.code, "COUNT", "count={count}");
    }
}

fn conditional(threshold: u32) -> Project {
    let json = r#"{
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"seed","op":{"constant":0}},
            {"id":"iterate","op":{"while_loop":{"body":{"id":"inc","version":1},
             "max_iterations":3}},"inputs":["seed"]},
            {"id":"final","op":"display","inputs":["iterate"]}
        ]},
        "subgraphs":[{"id":"inc","version":1,"output":"increment","stop":"done",
        "graph":{"nodes":[
            {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
            {"id":"index","op":{"param":{"index":1,"ty":"number"}}},
            {"id":"one","op":{"constant":1}},
            {"id":"threshold","op":{"constant":THRESHOLD}},
            {"id":"increment","op":"add","inputs":["state","one"]},
            {"id":"done","op":"greater","inputs":["increment","threshold"]}
        ]}}]
    }"#
    .replace("THRESHOLD", &threshold.to_string());
    Project::read(json.as_bytes()).unwrap()
}

#[test]
fn while_loop_keeps_the_iteration_that_sets_stop_even_at_the_limit() {
    for threshold in [0, 2] {
        let report = run_project(&conditional(threshold), 2).unwrap();
        let iterations = threshold + 1;
        assert_eq!(
            report.outputs["final"],
            Value::Number(f64::from(iterations))
        );
        assert_eq!(
            report
                .trace
                .iter()
                .filter(|m| m.id.contains("increment"))
                .count(),
            iterations as usize
        );
    }
}

#[test]
fn while_loop_does_not_publish_a_partial_state_on_exhaustion() {
    let error = run_project(&conditional(3), 2).unwrap_err();
    assert_eq!(error.code, "ITERATION_LIMIT");
}

#[test]
fn sequence_passes_step_results_but_cleanup_receives_the_original_input() {
    // Only the original value 2 is a valid array index. Neither 5 nor 10 is valid.
    let project = Project::read(
        br#"{
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"seed","op":{"constant":2}},
            {"id":"pipeline","op":{"sequence":{
                "steps":[{"id":"plus","version":1},{"id":"scale","version":1}],
                "cleanup":{"id":"cleanup","version":1}
            }},"inputs":["seed"]},
            {"id":"final","op":"display","inputs":["pipeline"]}
        ]},
        "subgraphs":[
            {"id":"cleanup","version":1,"output":"cleanup_lookup","graph":{"nodes":[
                {"id":"x","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"items","op":{"constant":[0,1,99]}},
                {"id":"cleanup_lookup","op":"index","inputs":["items","x"]}
            ]}},
            {"id":"scale","version":1,"output":"times_two","graph":{"nodes":[
                {"id":"x","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"two","op":{"constant":2}},
                {"id":"times_two","op":"multiply","inputs":["x","two"]}
            ]}},
            {"id":"plus","version":1,"output":"plus_three","graph":{"nodes":[
                {"id":"x","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"three","op":{"constant":3}},
                {"id":"plus_three","op":"add","inputs":["x","three"]}
            ]}}
        ]
    }"#,
    )
    .unwrap();

    for jobs in [1, 4] {
        let report = run_project(&project, jobs).unwrap();
        assert_eq!(report.outputs["final"], Value::Number(10.0));
        let local_ids = ["plus_three", "times_two", "cleanup_lookup"];
        let observed: Vec<_> = report
            .trace
            .iter()
            .filter_map(|m| local_ids.iter().copied().find(|id| m.id.contains(id)))
            .collect();
        assert_eq!(observed, local_ids);
    }
}
