use onm_core::{Diagnostic, Op, Project, Value};
use onm_engine::{run_project, run_project_detailed};

fn accumulate(len: usize, count: usize, also_sum: bool) -> Project {
    let values: Vec<_> = (1..=len).collect();
    let extra = if also_sum {
        r#",{"id":"whole","op":"sum","inputs":["items"]}"#
    } else {
        ""
    };
    let json = r#"{
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"count","op":{"constant":COUNT}},
            {"id":"seed","op":{"constant":7}},
            {"id":"data","op":{"constant":VALUES}},
            {"id":"iterate","op":{"for_loop":{"body":{"id":"step","version":1}}},
             "inputs":["count","seed","data"]},
            {"id":"states","op":"history","inputs":["iterate"]},
            {"id":"final","op":"display","inputs":["iterate"]},
            {"id":"history","op":"display","inputs":["states"]}
        ]},
        "subgraphs":[{"id":"step","version":1,"output":"next","graph":{"nodes":[
            {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
            {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
            {"id":"items","op":{"param":{"index":2,"ty":"array"}}},
            {"id":"get","op":"index","inputs":["items","i"]},
            {"id":"next","op":"add","inputs":["state","get"]}
            EXTRA
        ]}}]
    }"#
    .replace("COUNT", &count.to_string())
    .replace("VALUES", &format!("{values:?}"))
    .replace("EXTRA", extra);
    Project::read(json.as_bytes()).unwrap()
}

#[test]
fn indexed_invariant_fits_budget_and_preserves_all_partial_sums() {
    let project = accumulate(3000, 3000, false);
    let history = Value::Array((1..=3000).map(|i| f64::from(7 + i * (i + 1) / 2)).collect());
    for jobs in [1, 4] {
        let report = run_project(&project, jobs).unwrap();
        assert_eq!(report.outputs["final"], Value::Number(4_501_507.0));
        assert_eq!(report.outputs["history"], history);
    }
}

#[test]
fn zero_iterations_never_index_the_array() {
    for len in [0, 3] {
        let project = accumulate(len, 0, false);
        for jobs in [1, 4] {
            let report = run_project(&project, jobs).unwrap();
            assert_eq!(report.outputs["final"], Value::Number(7.0));
            assert_eq!(report.outputs["history"], Value::Array(vec![]));
        }
    }
}

#[test]
fn first_missing_element_reports_index_and_iteration() {
    for len in [0, 3] {
        let project = accumulate(len, len + 1, false);
        for jobs in [1, 4] {
            let error = run_project(&project, jobs).unwrap_err();
            assert_eq!(error.code, "INDEX");
            assert_eq!(error.node, format!("iterate[{len}]/step@1/get"));
        }
    }
}

#[test]
fn any_whole_array_consumer_retains_normal_parameter_copy_budget() {
    // 3000 materializations of 3000 f64s exceed 64 MiB.
    let project = accumulate(3000, 3000, true);
    for jobs in [1, 4] {
        let error = run_project(&project, jobs).unwrap_err();
        assert_eq!(error.code, "LIMIT");
        assert!(error.node.ends_with("/step@1/items"), "{error:?}");
    }
}

#[test]
fn two_calls_to_the_same_body_bind_their_own_array() {
    let mut project = accumulate(3, 3, false);
    let nodes = &mut project.graph.nodes;
    let copy = |id: &str| nodes.iter().find(|node| node.id == id).unwrap().clone();
    let mut data = copy("data");
    data.id = "other_data".into();
    data.op = Op::Constant(Value::Array(vec![30.0, -2.0, 5.0]));
    let mut second = copy("iterate");
    second.id = "second".into();
    second.inputs[2] = data.id.clone();
    let mut display = copy("final");
    display.id = "other_final".into();
    display.inputs[0] = second.id.clone();
    nodes.extend([data, second, display]);

    for jobs in [1, 4] {
        let report = run_project(&project, jobs).unwrap();
        assert_eq!(report.outputs["final"], Value::Number(13.0));
        assert_eq!(report.outputs["other_final"], Value::Number(40.0));
    }
}

#[test]
fn simultaneous_index_errors_follow_scheduler_order_inside_iteration() {
    let mut project = accumulate(2, 3, false);
    let nodes = &mut project.subgraphs[0].graph.nodes;
    let mut another = nodes.iter().find(|n| n.id == "get").unwrap().clone();
    // Deliberately append the lexically earlier consumer last.
    another.id = "also_get".into();
    nodes.push(another);
    for jobs in [1, 4] {
        let error = run_project_detailed(&project, jobs).unwrap_err();
        assert_eq!(
            error.primary,
            Diagnostic::new("INDEX", "iterate[2]/step@1/also_get")
        );
        assert_eq!(
            error.related,
            [Diagnostic::new("INDEX", "iterate[2]/step@1/get")]
        );
    }
}
