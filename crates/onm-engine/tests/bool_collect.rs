use onm_core::{Diagnostic, Project, Value};
use onm_engine::run_project;

const GRAPH: &str = r#"{
  "schema_version":2,"layout":{},
  "graph":{"nodes":[
    {"id":"limit","op":{"constant":8}},
    {"id":"seed","op":{"constant":false}},
    {"id":"loop","op":{"for_loop":{"body":{"id":"flip","version":1},"early_exit":true}},"inputs":["limit","seed"]},
    {"id":"primary","op":{"collect":{"accept":"keep"}},"inputs":["loop"]},
    {"id":"before","op":{"collect":{"value":"state","accept":"keep"}},"inputs":["loop"]},
    {"id":"flags","op":{"collect":{"value":"keep","accept":"all"}},"inputs":["loop"]},
    {"id":"indices","op":{"collect":{"value":"i","accept":"keep"}},"inputs":["loop"]},
    {"id":"completed","op":"iterations","inputs":["loop"]},
    {"id":"new","op":"display","inputs":["primary"]},
    {"id":"old","op":"display","inputs":["before"]},
    {"id":"mask","op":"display","inputs":["flags"]},
    {"id":"positions","op":"display","inputs":["indices"]},
    {"id":"count","op":"display","inputs":["completed"]}
  ]},
  "subgraphs":[{"id":"flip","version":1,"output":"next","stop":"done",
    "exports":["state","keep","all","i"],"graph":{"nodes":[
      {"id":"state","op":{"param":{"index":0,"ty":"bool"}}},
      {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
      {"id":"next","op":"bool_not","inputs":["state"]},
      {"id":"zero","op":{"constant":0}},
      {"id":"two","op":{"constant":2}},
      {"id":"all","op":{"constant":true}},
      {"id":"keep","op":"greater","inputs":["i","zero"]},
      {"id":"done","op":"greater","inputs":["i","two"]}
    ]}}]
}"#;

fn bits(values: &[bool]) -> Value {
    Value::BoolTensor {
        shape: vec![values.len().to_string()],
        values: values.to_vec(),
    }
}

#[test]
fn independent_boolean_values_and_masks_keep_order_through_stop() {
    let p = Project::read(GRAPH.as_bytes()).unwrap();
    let saved = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&saved, jobs).unwrap();
        assert_eq!(r.outputs["count"], Value::Number(4.));
        assert_eq!(r.outputs["mask"], bits(&[false, true, true, true]));
        assert_eq!(r.outputs["positions"], Value::Array(vec![1., 2., 3.]));
        assert_eq!(r.outputs["new"], bits(&[false, true, false]));
        assert_eq!(r.outputs["old"], bits(&[true, false, true]));
    }
}

#[test]
fn zero_iterations_and_no_accepted_samples_keep_rank_one() {
    for n in [0, 1] {
        let src = GRAPH.replace(r#""constant":8"#, &format!(r#""constant":{n}"#));
        let p = Project::read(src.as_bytes()).unwrap();
        let r = run_project(&p, 1).unwrap();
        assert_eq!(r.outputs["new"], bits(&[]));
        assert_eq!(r.outputs["old"], bits(&[]));
        assert_eq!(r.outputs["mask"], bits(&vec![false; n]));
        assert_eq!(r.outputs["positions"], Value::Array(vec![]));
    }
}

#[test]
fn boolean_collection_still_requires_exported_value_and_boolean_filter() {
    for (fields, code) in [
        (r#""value":"done","accept":"keep""#, "COLLECT"),
        (r#""value":"state","accept":"i""#, "TYPE"),
    ] {
        let src = GRAPH.replace(r#""value":"state","accept":"keep""#, fields);
        let p = Project::read(src.as_bytes()).unwrap();
        assert_eq!(
            run_project(&p, 1).unwrap_err(),
            Diagnostic::new(code, "before")
        );
    }
}
