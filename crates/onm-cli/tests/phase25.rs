#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    env, fs,
    process::{self, Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

fn invoke(project: &Value, command: &str) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = env::temp_dir().join(format!(
        "onm25-{}-{} 計測.onm",
        process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let file = fs::File::create_new(&path).unwrap();
    serde_json::to_writer(file, project).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .args(["--lang", "ja", "--jobs", "2", command])
        .arg(&path)
        .output();
    fs::remove_file(path).unwrap();
    output.unwrap()
}

fn checked(project: &Value) {
    let output = invoke(project, "check");
    assert!(output.status.success(), "{output:?}");
}

fn run(project: &Value) -> Value {
    checked(project);
    let output = invoke(project, "run");
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn fails(project: &Value, command: &str, code: &str) {
    let output = invoke(project, command);
    let message = std::str::from_utf8(&output.stderr).unwrap();
    assert!(!output.status.success(), "{command} accepted {project}");
    assert!(
        message.contains(&format!("[{code}]")),
        "{command}: {message}"
    );
    assert!(
        output.stdout.is_empty(),
        "partial output on failure: {output:?}"
    );
}

fn invalid(project: &Value, code: &str) {
    for command in ["check", "run"] {
        fails(project, command, code);
    }
}

fn suffix(version: u32, text: &str) -> Value {
    json!({
        "id":"単位", "version":version, "output":"result",
        "graph":{"nodes":[
            {"id":"value","op":{"param":{"index":0,"ty":"text"}}},
            {"id":"suffix","op":{"constant":text}},
            {"id":"result","op":"concat","inputs":["value","suffix"]}
        ]}
    })
}

fn nested() -> Value {
    json!({
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"value","op":{"constant":"測定値 3"}},
            {"id":"outer","op":{"call":{"id":"format","version":1}},"inputs":["value"]},
            {"id":"direct","op":{"call":{"id":"単位","version":2}},"inputs":["value"]},
            {"id":"旧版","op":"display","inputs":["outer"]},
            {"id":"新版","op":"display","inputs":["direct"]}
        ]},
        "subgraphs":[
            {
                "id":"format","version":1,"output":"result",
                "graph":{"nodes":[
                    {"id":"value","op":{"param":{"index":0,"ty":"text"}}},
                    {"id":"result","op":{"call":{"id":"単位","version":1}},"inputs":["value"]}
                ]}
            },
            suffix(2," mV"),suffix(1," V")
        ]
    })
}

#[test]
fn nested_and_direct_calls_resolve_distinct_versions_with_utf8_ids() {
    let mut project = nested();
    let expected = json!({"旧版":"測定値 3 V","新版":"測定値 3 mV"});
    assert_eq!(run(&project), expected);
    project["subgraphs"].as_array_mut().unwrap().reverse();
    assert_eq!(run(&project), expected);
}

#[test]
fn missing_or_duplicate_version_is_not_resolved_by_registration_order() {
    let mut project = nested();
    project["subgraphs"][0]["graph"]["nodes"][1]["op"]["call"]["version"] = json!(3);
    invalid(&project, "UNKNOWN_GRAPH");
    let mut project = nested();
    project["subgraphs"]
        .as_array_mut()
        .unwrap()
        .push(suffix(1, " A"));
    invalid(&project, "DUPLICATE_GRAPH");
}

#[test]
fn call_arguments_and_parameter_indices_are_validated_before_execution() {
    let mut project = nested();
    project["graph"]["nodes"][0]["op"]["constant"] = json!(5);
    invalid(&project, "TYPE");
    let mut project = nested();
    project["graph"]["nodes"][1]["inputs"] = json!([]);
    invalid(&project, "ARITY");
    let mut project = nested();
    project["subgraphs"][0]["graph"]["nodes"][0]["op"]["param"]["index"] = json!(1);
    invalid(&project, "PARAM");
}

#[test]
fn indirect_recursion_and_missing_local_output_are_rejected() {
    let mut project = nested();
    project["subgraphs"][2]["graph"]["nodes"][2] =
        json!({"id":"result","op":{"call":{"id":"format","version":1}},"inputs":["value"]});
    invalid(&project, "RECURSION");
    let mut project = nested();
    // A producer in the caller cannot supply a missing local output.
    project["subgraphs"][0]["output"] = json!("outer");
    invalid(&project, "OUTPUT");
}

fn loop_project() -> Value {
    json!({
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"count","op":{"constant":3}},
            {"id":"start","op":{"constant":10}},
            {"id":"loop","op":{"for_loop":{"body":{"id":"step","version":1}}},"inputs":["count","start"]},
            {"id":"series","op":"history","inputs":["loop"]},
            {"id":"out","op":"display","inputs":["series"]}
        ]},
        "subgraphs":[{
            "id":"step","version":1,"output":"next",
            "graph":{"nodes":[
                {"id":"i","op":{"param":{"index":1,"ty":"number"}}},
                {"id":"state","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"next","op":"subtract","inputs":["state","i"]}
            ]}
        }]
    })
}

#[test]
fn history_contains_post_iteration_states_and_requires_a_direct_loop() {
    let mut project = loop_project();
    assert_eq!(run(&project), json!({"out":[10.0,9.0,7.0]}));
    project["graph"]["nodes"][0]["op"]["constant"] = json!(0);
    assert_eq!(run(&project), json!({"out":[]}));
    project["graph"]["nodes"][3]["inputs"] = json!(["start"]);
    invalid(&project, "HISTORY");
}

#[test]
fn while_requires_boolean_stop_and_enforces_runtime_limit() {
    let mut project = loop_project();
    project["graph"]["nodes"][2] = json!({
        "id":"loop","op":{"while_loop":{"body":{"id":"step","version":1},"max_iterations":2}},
        "inputs":["start"]
    });
    project["graph"]["nodes"].as_array_mut().unwrap().remove(3);
    project["graph"]["nodes"][3]["inputs"] = json!(["loop"]);
    invalid(&project, "STOP");
    project["subgraphs"][0]["stop"] = json!("next");
    invalid(&project, "STOP");
    project["subgraphs"][0]["stop"] = json!("done");
    project["subgraphs"][0]["graph"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"done","op":{"constant":false}}));
    checked(&project);
    fails(&project, "run", "ITERATION_LIMIT");

    // Stop after i=1, including that iteration's update (10 - 0 - 1).
    let nodes = &mut project["subgraphs"][0]["graph"]["nodes"];
    nodes[3] = json!({"id":"done","op":"greater","inputs":["i","zero"]});
    nodes
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"zero","op":{"constant":0}}));
    assert_eq!(run(&project), json!({"out":9.0}));
}

#[test]
fn negative_count_is_a_runtime_error_only() {
    let mut project = loop_project();
    project["graph"]["nodes"][0]["op"]["constant"] = json!(-1);
    checked(&project);
    fails(&project, "run", "COUNT");
}
