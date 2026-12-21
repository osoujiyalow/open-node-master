use onm_core::{Diagnostic, Kind, Project, Scalar, Value, Vector};
use onm_engine::{debug_project, run_project};

const MAX: &str = "18446744073709551615";
const MIN: &str = "-9223372036854775808";
const GRAPH: &str = r#"{
  "schema_version":2,"layout":{},
  "graph":{"nodes":[
    {"id":"limit","op":{"constant":3}},
    {"id":"start","op":{"constant":{"dtype":"u64","value":"18446744073709551615"}}},
    {"id":"loop","op":{"for_loop":{"body":{"id":"step","version":1}}},"inputs":["limit","start"]},
    {"id":"primary","op":{"collect":{"accept":"keep"}},"inputs":["loop"]},
    {"id":"signed","op":{"collect":{"accept":"keep","value":"low"}},"inputs":["loop"]},
    {"id":"float","op":{"collect":{"accept":"keep","value":"small"}},"inputs":["loop"]},
    {"id":"numbers","op":{"collect":{"accept":"keep","value":"i"}},"inputs":["loop"]},
    {"id":"size","op":"size","inputs":["primary"]},
    {"id":"length","op":"display","inputs":["size"]},
    {"id":"u","op":"display","inputs":["primary"]},
    {"id":"s","op":"display","inputs":["signed"]},
    {"id":"f","op":"display","inputs":["float"]},
    {"id":"n","op":"display","inputs":["numbers"]}
    EXTRA
  ]},
  "subgraphs":[{"id":"step","version":1,"output":"state","exports":["keep","low","small","i","text"],
    "graph":{"nodes":[
      {"id":"state","op":{"param":{"index":0,"ty":{"scalar":"u64"}}}},
      {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
      {"id":"keep","op":{"constant":true}},
      {"id":"low","op":{"constant":{"dtype":"i64","value":"-9223372036854775808"}}},
      {"id":"small","op":{"constant":{"dtype":"f32","value":"1.25"}}},
      {"id":"text","op":{"constant":"123"}}
    ]}}]
}"#;

fn project(count: usize, keep: bool, index: bool) -> Project {
    let extra = if index {
        r#",
      {"id":"one","op":{"constant":1}},
      {"id":"item","op":"index","inputs":["primary","one"]},
      {"id":"picked","op":"display","inputs":["item"]}"#
    } else {
        ""
    };
    let src = GRAPH
        .replace("EXTRA", extra)
        .replace(r#""constant":3"#, &format!(r#""constant":{count}"#))
        .replace("true", &keep.to_string());
    Project::read(src.as_bytes()).unwrap()
}

fn vector(dtype: Kind, value: &str, n: usize) -> Value {
    Value::Vector(Vector {
        dtype,
        values: vec![value.to_owned(); n],
    })
}

#[test]
fn simultaneous_collectors_preserve_each_output_kind_and_exact_extremes() {
    let p = project(3, true, true);
    let saved = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&saved, jobs).unwrap();
        assert_eq!(r.outputs["u"], vector(Kind::U64, MAX, 3));
        assert_eq!(r.outputs["s"], vector(Kind::I64, MIN, 3));
        assert_eq!(r.outputs["f"], vector(Kind::F32, "1.25", 3));
        assert_eq!(r.outputs["n"], Value::Array(vec![0., 1., 2.]));
        assert_eq!(r.outputs["length"], Value::Number(3.));
        assert_eq!(
            r.outputs["picked"],
            Value::Typed(Scalar {
                dtype: Kind::U64,
                value: MAX.into()
            })
        );
    }
}

#[test]
fn empty_collections_have_declared_kinds_without_a_first_sample() {
    for p in [project(0, true, false), project(4, false, false)] {
        let r = run_project(&p, 1).unwrap();
        assert_eq!(r.outputs["u"], vector(Kind::U64, MAX, 0));
        assert_eq!(r.outputs["s"], vector(Kind::I64, MIN, 0));
        assert_eq!(r.outputs["f"], vector(Kind::F32, "1.25", 0));
        assert_eq!(r.outputs["n"], Value::Array(vec![]));
        assert_eq!(r.outputs["length"], Value::Number(0.));
    }
    assert_eq!(
        run_project(&project(3, false, true), 1).unwrap_err(),
        Diagnostic::new("INDEX", "item")
    );
}

#[test]
fn reject_numeric_looking_text_and_non_boolean_predicate() {
    for (from, to) in [
        (r#""value":"low""#, r#""value":"text""#),
        (
            r#""accept":"keep","value":"low""#,
            r#""accept":"small","value":"low""#,
        ),
    ] {
        let src = GRAPH.replace("EXTRA", "").replace(from, to);
        let p = Project::read(src.as_bytes()).unwrap();
        assert_eq!(
            run_project(&p, 1).unwrap_err(),
            Diagnostic::new("TYPE", "signed")
        );
    }
}

#[test]
fn only_accepted_samples_reserve_vector_storage_during_loop() {
    let reserved = |keep| {
        let mut bytes = None;
        debug_project(&project(10, keep, false), &mut |event| {
            if event.path == "loop" && event.output.is_some() {
                bytes = Some(event.reserved);
            }
            Ok(())
        })
        .unwrap();
        bytes.unwrap()
    };
    let per_iteration =
        8 + 3 * std::mem::size_of::<String>() + MAX.len() + MIN.len() + "1.25".len();
    assert_eq!(reserved(true) - reserved(false), 10 * per_iteration);
}

#[test]
fn typed_collectors_also_count_toward_work_limit() {
    let mut p = project(2000, false, false);
    let first = p
        .graph
        .nodes
        .iter()
        .find(|n| n.id == "primary")
        .unwrap()
        .clone();
    p.graph.nodes.extend((1..500).map(|i| {
        let mut node = first.clone();
        node.id = format!("typed_{i}");
        node
    }));
    assert_eq!(run_project(&p, 1).unwrap_err().code, "LIMIT");
}
