use onm_core::{Diagnostic, Project, Value};
use onm_engine::run_project;

fn paired(a: &[i32], b: &[i32], shortest: bool, cap: usize) -> Project {
    let src = r#"{
      "schema_version":2,"layout":{},
      "graph":{"nodes":[
        {"id":"left","op":{"constant":LEFT}},
        {"id":"right","op":{"constant":RIGHT}},
        {"id":"length","op":{"array_trip_count":{"shortest":MODE}},"inputs":["left","right"]},
        {"id":"zero","op":{"constant":0}},
        {"id":"cap","op":{"constant":CAP}},
        {"id":"count","op":"clamp","inputs":["length","zero","cap"]},
        {"id":"loop","op":{"for_loop":{"body":{"id":"pair","version":1}}},"inputs":["count","zero","left","right"]},
        {"id":"history","op":"history","inputs":["loop"]},
        {"id":"series","op":"display","inputs":["history"]},
        {"id":"total","op":"display","inputs":["loop"]},
        {"id":"available","op":"display","inputs":["length"]}
      ]},
      "subgraphs":[{"id":"pair","version":1,"output":"next","graph":{"nodes":[
        {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
        {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
        {"id":"a","op":{"param":{"index":2,"ty":"array"}}},
        {"id":"b","op":{"param":{"index":3,"ty":"array"}}},
        {"id":"x","op":"index","inputs":["a","i"]},
        {"id":"y","op":"index","inputs":["b","i"]},
        {"id":"product","op":"multiply","inputs":["x","y"]},
        {"id":"next","op":"add","inputs":["state","product"]}
      ]}}]
    }"#
    .replace("LEFT",&format!("{a:?}"))
    .replace("RIGHT",&format!("{b:?}"))
    .replace("MODE",&shortest.to_string())
    .replace("CAP",&cap.to_string());
    Project::read(src.as_bytes()).unwrap()
}

fn check(p: Project, available: f64, expected: &[f64]) {
    let saved = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&saved, jobs).unwrap();
        assert_eq!(r.outputs["available"], Value::Number(available));
        assert_eq!(r.outputs["series"], Value::Array(expected.to_vec()));
        assert_eq!(
            r.outputs["total"],
            Value::Number(expected.last().copied().unwrap_or(0.0))
        );
    }
}

#[test]
fn paired_products_obey_count_and_cap() {
    let a = &[2, 3, 4];
    let b = &[10, -1, 5];
    check(paired(a, b, false, 10), 3., &[20., 17., 37.]);
    check(paired(a, b, false, 2), 3., &[20., 17.]);
    check(paired(a, b, false, 0), 3., &[]);
    check(paired(&[], &[], false, 5), 0., &[]);
    check(paired(a, &[], true, 5), 0., &[]);
    check(paired(&a[..2], b, true, 3), 2., &[20., 17.]);
    check(paired(a, &b[..2], true, 3), 2., &[20., 17.]);
}

#[test]
fn strict_mismatch_precedes_clamp_even_when_cap_is_zero() {
    for jobs in [1, 4] {
        for cap in [0, 5] {
            let p = paired(&[], &[1], false, cap);
            assert_eq!(
                run_project(&p, jobs).unwrap_err(),
                Diagnostic::new("ARRAY_LENGTH_MISMATCH", "length")
            );
        }
    }
}

fn dynamic(options: &str, inputs: &str, version: u32) -> Result<Project, Diagnostic> {
    let src = r#"{
        "schema_version":VERSION,"layout":{},"subgraphs":[],
        "graph":{"nodes":[
            {"id":"a","op":{"constant":[1,2,3]}},
            {"id":"b","op":{"constant":[4,5,6]}},
            {"id":"empty","op":{"constant":[]}},
            {"id":"one","op":{"constant":1}},
            {"id":"built","op":"append","inputs":["empty","one"]},
            {"id":"count","op":{"array_trip_count":OPTIONS},"inputs":INPUTS},
            {"id":"result","op":"display","inputs":["count"]}
        ]}
    }"#
    .replace("VERSION", &version.to_string())
    .replace("OPTIONS", options)
    .replace("INPUTS", inputs);
    Project::read(src.as_bytes())
}

#[test]
fn third_runtime_array_controls_minimum_and_default_is_strict() {
    let inputs = r#"["a","b","built"]"#;
    let strict = dynamic("{}", inputs, 2).unwrap();
    let shortest = dynamic(r#"{"shortest":true}"#, inputs, 2).unwrap();
    for jobs in [1, 4] {
        assert_eq!(
            run_project(&strict, jobs).unwrap_err(),
            Diagnostic::new("ARRAY_LENGTH_MISMATCH", "count")
        );
        assert_eq!(
            run_project(&shortest, jobs).unwrap().outputs["result"],
            Value::Number(1.)
        );
    }
}

#[test]
fn count_requires_two_or_more_arrays_and_v2() {
    for (inputs, code) in [
        ("[]", "ARITY"),
        (r#"["a"]"#, "ARITY"),
        (r#"["a","b","one"]"#, "TYPE"),
    ] {
        let err = dynamic("{}", inputs, 2)
            .and_then(|p| run_project(&p, 1))
            .unwrap_err();
        assert_eq!(err, Diagnostic::new(code, "count"));
    }
    let inputs = r#"["a","b"]"#;
    assert_eq!(
        dynamic("{}", inputs, 1).unwrap_err(),
        Diagnostic::new("VERSION", "count")
    );
    assert_eq!(
        dynamic(r#"{"shortest":false,"extra":1}"#, inputs, 2)
            .unwrap_err()
            .code,
        "JSON"
    );
}
