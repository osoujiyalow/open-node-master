//! Scenario 1 — virtual clock, finite mock output and generation-tagged frames.
use onm_sdk::synchronized::{Report, run};
use serde_json::{Value, json};

fn scenario(events: Vec<Value>) -> Value {
    json!({
        "plan": {
            "device":"mock0", "name":"同期 / sync", "channels":["ao0"],
            "hz":100, "samples":2, "capacity":8, "deadline_ms":100,
            "values":[[1],[2]], "trigger":"rising",
            "events":[{"ms":10, "edge":"rising"}]
        },
        "generation_notifications":true, "events":events
    })
}

fn image(ms: u32, generation: u32, pixel: u8) -> Value {
    json!({"kind":"image", "ms":ms, "generation":generation,
           "number":generation-1, "pixels":[pixel]})
}

fn done(ms: u32, generation: u32) -> Value {
    json!({"kind":"done", "ms":ms, "generation":generation})
}

fn simulate(input: Value) -> Report {
    run(serde_json::from_value(input).unwrap()).unwrap()
}

fn failure(report: &Report, code: &str, node: &str) {
    let fault = report.primary.as_ref().unwrap();
    assert_eq!(fault.code, code);
    assert_eq!(fault.node, node);
}

#[test]
fn commit_waits_for_both_events_in_either_order() {
    for events in [
        vec![image(15, 1, 44), done(40, 1)],
        vec![done(30, 1), image(40, 1, 44)],
        vec![image(40, 1, 44), done(40, 1)],
    ] {
        let r = simulate(scenario(events));
        assert!(r.primary.is_none() && r.related.is_empty());
        assert!(r.stopped && r.released);
        assert_eq!(r.starts_ms, [10]);
        assert_eq!((r.accepted, r.generated, r.elapsed_ms), (2, 2, 40));
        assert_eq!(r.commits.len(), 1);
        let c = &r.commits[0];
        assert_eq!((c.generation, c.number, c.ms), (1, 0, 40));
        assert_eq!(c.rows, [vec![1.], vec![2.]]);
        assert_eq!(c.pixels, [44]);
    }
}

#[test]
fn retrigger_rejects_early_duplicate_and_stale_events() {
    let mut reused = image(55, 2, 88);
    reused["number"] = json!(0);
    let mut input = scenario(vec![
        image(5, 1, 99), // not armed by an edge yet
        done(11, 1),     // output still in progress
        image(15, 1, 44),
        image(16, 1, 55),
        done(30, 1),
        done(45, 1),
        image(50, 1, 66),
        reused,
        done(60, 2),
        done(61, 2),
        image(70, 2, 77),
    ]);
    input["plan"]["repeats"] = json!(1);
    input["plan"]["events"] = json!([
        {"ms":10,"edge":"rising"}, {"ms":12,"edge":"rising"}, {"ms":40,"edge":"rising"}
    ]);
    let r = simulate(input);
    assert!(r.primary.is_none() && r.stopped && r.released);
    assert_eq!(r.starts_ms, [10, 40]);
    assert_eq!((r.accepted, r.generated), (2, 4));
    assert_eq!((r.ignored_edges, r.ignored), (1, 7));
    assert_eq!(r.commits.len(), 2);
    for (c, (generation, number, ms, pixel)) in
        r.commits.iter().zip([(1, 0, 30, 44), (2, 1, 70, 77)])
    {
        assert_eq!((c.generation, c.number, c.ms), (generation, number, ms));
        assert_eq!(c.pixels, [pixel]);
        assert_eq!(c.rows, [vec![1.], vec![2.]]);
    }
}

#[test]
fn timeout_identifies_the_missing_step_without_inventing_completion() {
    for (trigger_ms, events, generated, missing) in [
        (101, vec![], 0, "trigger"),
        (85, vec![image(90, 1, 1)], 1, "output"),
        (10, vec![image(20, 1, 1), done(101, 1)], 2, "notification"),
        (10, vec![done(30, 1), image(101, 1, 1)], 2, "image"),
    ] {
        let mut input = scenario(events);
        input["plan"]["events"][0]["ms"] = json!(trigger_ms);
        let r = simulate(input);
        failure(&r, "TIMEOUT", missing);
        assert_eq!((r.accepted, r.generated, r.elapsed_ms), (2, generated, 100));
        assert!(r.commits.is_empty() && r.related.is_empty());
        assert!(r.stopped && r.released);
    }
}

#[test]
fn generation_notifications_require_positive_capability() {
    for omit in [false, true] {
        let mut input = scenario(vec![image(15, 1, 1), done(30, 1)]);
        if omit {
            input
                .as_object_mut()
                .unwrap()
                .remove("generation_notifications");
        } else {
            input["generation_notifications"] = json!(false);
        }
        assert_eq!(
            run(serde_json::from_value(input).unwrap())
                .unwrap_err()
                .code,
            "UNSUPPORTED"
        );
    }
}

#[test]
fn cancellation_and_cleanup_errors_remain_distinct() {
    let mut input = scenario(vec![
        image(15, 1, 1),
        json!({"kind":"cancel","ms":25}),
        done(30, 1),
    ]);
    input["fail_stop"] = json!(true);
    input["fail_release"] = json!(true);
    let r = simulate(input);
    failure(&r, "CANCELLED", "cancel");
    assert_eq!((r.elapsed_ms, r.generated), (25, 1));
    assert!(r.commits.is_empty() && !r.stopped && !r.released);
    let related: Vec<_> = r
        .related
        .iter()
        .map(|f| (f.code.as_str(), f.node.as_str()))
        .collect();
    assert_eq!(related, [("IO", "stop"), ("IO", "release")]);
}

#[test]
fn release_is_attempted_even_when_stop_fails_after_timeout() {
    let mut input = scenario(vec![done(30, 1)]);
    input["fail_stop"] = json!(true);
    let r = simulate(input);
    failure(&r, "TIMEOUT", "image");
    assert!(!r.stopped && r.released && r.commits.is_empty());
    assert_eq!(r.related.len(), 1);
    assert_eq!(r.related[0].code, "IO");
    assert_eq!(r.related[0].node, "stop");
}

#[test]
fn completed_output_keeps_its_commit_when_cleanup_fails() {
    for stage in ["stop", "release"] {
        let mut input = scenario(vec![done(30, 1), image(100, 1, 22)]);
        input[format!("fail_{stage}")] = json!(true);
        let r = simulate(input);
        failure(&r, "IO", stage);
        assert_eq!(
            (r.stopped, r.released),
            (stage != "stop", stage != "release")
        );
        assert_eq!(r.commits.len(), 1);
        assert_eq!(r.commits[0].ms, 100);
        assert!(r.related.is_empty());
    }
}

#[test]
fn overlapping_generations_commit_by_readiness_and_keep_prior_results_on_timeout() {
    let two = |events| {
        let mut input = scenario(events);
        input["plan"]["repeats"] = json!(1);
        input["plan"]["events"] = json!([{"ms":10,"edge":"rising"},{"ms":40,"edge":"rising"}]);
        simulate(input)
    };
    let report = two(vec![
        image(15, 1, 22),
        image(45, 2, 33),
        done(60, 2),
        done(75, 1),
    ]);
    assert!(report.primary.is_none());
    let actual: Vec<_> = report
        .commits
        .iter()
        .map(|c| (c.generation, c.ms, c.pixels[0]))
        .collect();
    assert_eq!(actual, [(2, 60, 33), (1, 75, 22)]);
    let partial = two(vec![image(15, 1, 22), done(30, 1), done(60, 2)]);
    failure(&partial, "TIMEOUT", "image");
    assert_eq!(partial.commits.len(), 1);
    assert_eq!(partial.commits[0].generation, 1);
    assert!(partial.stopped && partial.released);
}
