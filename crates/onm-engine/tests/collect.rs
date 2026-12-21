use onm_core::{Diagnostic, Project, Value};
use onm_engine::run_project;

const GRAPH: &str = r#"{
  "schema_version":2,"layout":{},
  "graph":{"nodes":[
    {"id":"limit","op":{"constant":8}},
    {"id":"seed","op":{"constant":10}},
    {"id":"loop","op":{"for_loop":{"body":{"id":"step","version":1},"early_exit":true}},"inputs":["limit","seed"]},
    {"id":"collect","op":{"collect":{"value":"sample","accept":"keep"}},"inputs":["loop"]},
    {"id":"primary","op":{"collect":{"accept":"keep"}},"inputs":["loop"]},
    {"id":"other","op":{"collect":{"value":"sample","accept":"skip"}},"inputs":["loop"]},
    {"id":"states","op":"history","inputs":["loop"]},
    {"id":"completed","op":"iterations","inputs":["loop"]},
    {"id":"samples","op":"display","inputs":["collect"]},
    {"id":"accepted","op":"display","inputs":["primary"]},
    {"id":"rejected","op":"display","inputs":["other"]},
    {"id":"history","op":"display","inputs":["states"]},
    {"id":"count","op":"display","inputs":["completed"]},
    {"id":"final","op":"display","inputs":["loop"]}
  ]},
  "subgraphs":[{"id":"step","version":1,"output":"next","stop":"done",
    "exports":["sample","keep","skip","label"],"graph":{"nodes":[
      {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
      {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
      {"id":"one","op":{"constant":1}},
      {"id":"two","op":{"constant":2}},
      {"id":"next","op":"add","inputs":["state","one"]},
      {"id":"label","op":{"constant":"false"}},
      {"id":"sample","op":"multiply","inputs":["i","i"]},
      {"id":"keep","op":"greater","inputs":["i","one"]},
      {"id":"skip","op":"bool_not","inputs":["keep"]},
      {"id":"done","op":"greater","inputs":["i","two"]}
    ]}}]
}"#;

#[test]
fn independent_collectors_include_stopping_sample_without_replaying_body() {
    let original = Project::read(GRAPH.as_bytes()).unwrap();
    let saved = Project::read(&original.to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 4, 1] {
        let r = run_project(&saved, jobs).unwrap();
        assert_eq!(r.outputs["samples"], Value::Array(vec![4., 9.]));
        assert_eq!(r.outputs["accepted"], Value::Array(vec![13., 14.]));
        assert_eq!(r.outputs["rejected"], Value::Array(vec![0., 1.]));
        assert_eq!(r.outputs["history"], Value::Array(vec![11., 12., 13., 14.]));
        assert_eq!(r.outputs["count"], Value::Number(4.));
        assert_eq!(r.outputs["final"], Value::Number(14.));
        assert_eq!(
            r.trace
                .iter()
                .filter(|m| m.id.ends_with("/step@1/sample"))
                .count(),
            4
        );
    }
}

#[test]
fn zero_iterations_and_all_rejected_return_empty_arrays() {
    for limit in [0, 2] {
        let src = GRAPH.replace(r#""constant":8"#, &format!(r#""constant":{limit}"#));
        let p = Project::read(src.as_bytes()).unwrap();
        let r = run_project(&p, 4).unwrap();
        for key in ["samples", "accepted"] {
            assert_eq!(r.outputs[key], Value::Array(vec![]));
        }
        assert_eq!(r.outputs["count"], Value::Number(f64::from(limit)));
        assert_eq!(r.outputs["final"], Value::Number(f64::from(limit + 10)));
        assert_eq!(
            r.outputs["rejected"],
            Value::Array([0., 1.][..limit as usize].to_vec())
        );
    }
}

fn failure(src: &str) -> Diagnostic {
    Project::read(src.as_bytes())
        .and_then(|p| run_project(&p, 1))
        .unwrap_err()
}

#[test]
fn collect_requires_public_supported_values_and_boolean_predicates() {
    for (fields, code) in [
        (r#""value":"i","accept":"keep""#, "COLLECT"),
        (r#""value":"next","accept":"keep""#, "COLLECT"),
        (r#""value":"","accept":"keep""#, "COLLECT"),
        (r#""accept":"done""#, "COLLECT"),
        (r#""accept":"""#, "COLLECT"),
        (r#""value":"label","accept":"keep""#, "TYPE"),
        (r#""accept":"sample""#, "TYPE"),
    ] {
        let src = GRAPH.replacen(r#""value":"sample","accept":"keep""#, fields, 1);
        assert_eq!(failure(&src), Diagnostic::new(code, "collect"), "{fields}");
    }
}

#[test]
fn direct_for_connection_required() {
    for (args, code) in [
        (r#"["seed"]"#, "COLLECT"),
        (r#"["states"]"#, "COLLECT"),
        ("[]", "ARITY"),
        (r#"["loop","limit"]"#, "ARITY"),
    ] {
        let src = GRAPH.replacen(r#""inputs":["loop"]"#, &format!(r#""inputs":{args}"#), 1);
        assert_eq!(failure(&src), Diagnostic::new(code, "collect"));
    }
}

#[test]
fn malformed_options_and_legacy_schema_rejected() {
    for fields in [
        "",
        r#""value":"sample""#,
        r#""value":null,"accept":"keep""#,
        r#""accept":"keep","extra":true"#,
    ] {
        let src = GRAPH.replacen(r#""value":"sample","accept":"keep""#, fields, 1);
        assert_eq!(Project::read(src.as_bytes()).unwrap_err().code, "JSON");
    }
    let legacy = GRAPH
        .replace(r#""schema_version":2,"layout":{}"#, r#""schema_version":1"#)
        .replace(r#","early_exit":true"#, "")
        .replace(r#""op":"iterations""#, r#""op":"display""#);
    assert_eq!(failure(&legacy), Diagnostic::new("VERSION", "collect"));
}

#[test]
fn nested_collectors_reset_each_invocation() {
    // The inner loop keeps j < outer index. The outer loop collects each resulting size.
    let src = r#"{"schema_version":2,"layout":{},"graph":{"nodes":[
      {"id":"limit","op":{"constant":4}},
      {"id":"seed","op":{"constant":0}},
      {"id":"outer","op":{"for_loop":{"body":{"id":"run","version":1}}},"inputs":["limit","seed"]},
      {"id":"sizes","op":{"collect":{"accept":"yes"}},"inputs":["outer"]},
      {"id":"result","op":"display","inputs":["sizes"]}
    ]},"subgraphs":[
      {"id":"run","version":1,"output":"size","exports":["yes"],"graph":{"nodes":[
        {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
        {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"yes","op":{"constant":true}},
        {"id":"max","op":{"constant":4}},
        {"id":"inner","op":{"for_loop":{"body":{"id":"pick","version":1}}},"inputs":["max","state","i"]},
        {"id":"values","op":{"collect":{"accept":"take"}},"inputs":["inner"]},
        {"id":"size","op":"size","inputs":["values"]}
      ]}},
      {"id":"pick","version":1,"output":"j","exports":["take"],"graph":{"nodes":[
        {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
        {"id":"j","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"threshold","op":{"param":{"index":2,"ty":"number"}}},
        {"id":"take","op":"less","inputs":["j","threshold"]}
      ]}}
    ]}"#;
    let p = Project::read(src.as_bytes()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(r.outputs["result"], Value::Array(vec![0., 1., 2., 3.]));
    }
}

#[test]
fn boolean_state_and_numeric_export_share_the_same_filter() {
    let src = r#"{"schema_version":2,"layout":{},"graph":{"nodes":[
      {"id":"limit","op":{"constant":4}},
      {"id":"seed","op":{"constant":false}},
      {"id":"loop","op":{"for_loop":{"body":{"id":"flip","version":1}}},"inputs":["limit","seed"]},
      {"id":"collect","op":{"collect":{"value":"sample","accept":"keep"}},"inputs":["loop"]},
      {"id":"result","op":"display","inputs":["collect"]}
    ]},"subgraphs":[
      {"id":"flip","version":1,"output":"next","exports":["sample","keep"],"graph":{"nodes":[
        {"id":"keep","op":{"param":{"index":0,"ty":"bool"}}},
        {"id":"sample","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"next","op":"bool_not","inputs":["keep"]}
      ]}}
    ]}"#;
    let p = Project::read(src.as_bytes()).unwrap();
    assert_eq!(
        run_project(&p, 4).unwrap().outputs["result"],
        Value::Array(vec![1., 3.])
    );
    let primary = Project::read(src.replace(r#""value":"sample","#, "").as_bytes()).unwrap();
    assert_eq!(
        run_project(&primary, 4).unwrap().outputs["result"],
        Value::BoolTensor {
            shape: vec!["2".into()],
            values: vec![false, false]
        }
    );
}

#[test]
fn rejected_samples_still_consume_work_budget() {
    let mut p = Project::read(br#"{
      "schema_version":2,"layout":{},"graph":{"nodes":[
        {"id":"limit","op":{"constant":2000}},
        {"id":"seed","op":{"constant":0}},
        {"id":"loop","op":{"for_loop":{"body":{"id":"reject","version":1}}},"inputs":["limit","seed"]},
        {"id":"collect","op":{"collect":{"accept":"never"}},"inputs":["loop"]},
        {"id":"result","op":"display","inputs":["collect"]}
      ]},"subgraphs":[
        {"id":"reject","version":1,"output":"state","exports":["never"],"graph":{"nodes":[
          {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
          {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
          {"id":"never","op":{"constant":false}}
        ]}}
      ]}"#).unwrap();
    let template = p
        .graph
        .nodes
        .iter()
        .find(|n| n.id == "collect")
        .unwrap()
        .clone();
    // One collector is affordable, and no samples are stored.
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["result"],
        Value::Array(vec![])
    );
    p.graph.nodes.extend((1..500).map(|i| {
        let mut collector = template.clone();
        collector.id = format!("collect_{i}");
        collector
    }));
    // 2,000 x 500 predicates alone exhaust the budget before counting body nodes.
    assert_eq!(run_project(&p, 1).unwrap_err().code, "LIMIT");
}
