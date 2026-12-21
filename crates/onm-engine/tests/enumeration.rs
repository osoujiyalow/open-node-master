//! A real v2 project, including the draft -> save -> reopen path.
use onm_core::{
    Op, Project, Value,
    enumeration::{EnumItem, EnumValue},
    validate_project,
};
use onm_engine::run_project;

const SAMPLE: &str = include_str!("../../../examples/enumeration.onm");
fn sample() -> Project {
    Project::read(SAMPLE.as_bytes()).unwrap()
}

#[test]
fn selection_is_not_a_label_or_an_array_position() {
    let mut p = sample();
    let original = run_project(&p, 1).unwrap().outputs;
    assert_eq!(original["output"], Value::Number(42.));
    assert_eq!(
        original["selected"],
        Value::Enum(EnumValue {
            type_id: "mode".into(),
            id: 2
        })
    );
    let Op::EnumSelect { definition, .. } = &mut p.graph.nodes[0].op else {
        panic!()
    };
    definition.items[1].ja = Some("収録中".into());
    definition.items.reverse();
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(run_project(&reopened, 4).unwrap().outputs, original);
    let branch = reopened
        .graph
        .nodes
        .iter()
        .find(|n| n.id == "branch")
        .unwrap();
    assert_eq!(branch.inputs, ["mode"]);
}

#[test]
fn validation_rejects_stale_items_mismatched_types_and_unreachable_bad_arms() {
    for (old, new, code) in [
        ("\"selected\":2", "\"selected\":1", "ENUM_UNKNOWN"),
        ("\"id\":2,", "\"id\":0,", "ENUM_DUPLICATE"),
        (
            "\"type_id\":\"mode\",\"arms\"",
            "\"type_id\":\"other\",\"arms\"",
            "ENUM_TYPE",
        ),
        ("\"0\":0", "\"0\":false", "TYPE"),
        ("\"0\":0", "\"1\":0", "ENUM_UNKNOWN"),
        ("\"0\":0,", "", "ENUM_MISSING"),
    ] {
        let p = Project::read(SAMPLE.replace(old, new).as_bytes()).unwrap();
        assert_eq!(validate_project(&p).unwrap_err().code, code, "{old}");
    }
}

#[test]
fn fallback_covers_new_ids_but_never_an_unregistered_id() {
    let mut p = sample();
    let Op::EnumSelect {
        definition,
        selected,
    } = &mut p.graph.nodes[0].op
    else {
        panic!()
    };
    definition.items.push(EnumItem {
        id: u32::MAX,
        name: "予備".into(),
        ja: None,
        en: None,
    });
    *selected = u32::MAX;
    let err = validate_project(&p).unwrap_err();
    assert_eq!(err.code, "ENUM_MISSING");
    assert!(err.node.contains("4294967295"));
    let Op::EnumCase { default, .. } = &mut p.graph.nodes[1].op else {
        panic!()
    };
    *default = Some(Value::Number(-1.));
    assert_eq!(
        run_project(&p, 2).unwrap().outputs["output"],
        Value::Number(-1.)
    );
    let Op::EnumSelect { selected, .. } = &mut p.graph.nodes[0].op else {
        panic!()
    };
    *selected = 1;
    assert_eq!(validate_project(&p).unwrap_err().code, "ENUM_UNKNOWN");
}

#[test]
fn persisted_arms_must_use_canonical_unique_u32_ids() {
    for key in ["00", "-1", "+0", "4294967296", "2"] {
        assert!(
            Project::read(
                SAMPLE
                    .replace("\"0\":0", &format!("\"{key}\":0"))
                    .as_bytes()
            )
            .is_err(),
            "{key}"
        );
    }
    assert!(
        Project::read(
            SAMPLE
                .replace("\"arms\":", "\"default\":null,\"arms\":")
                .as_bytes()
        )
        .is_err()
    );
    assert_eq!(
        Project::read(
            SAMPLE
                .replace("\"schema_version\": 2", "\"schema_version\": 1")
                .as_bytes()
        )
        .unwrap_err()
        .code,
        "VERSION"
    );
}

#[test]
fn typed_f64_arms_are_native_numbers_for_array_consumers() {
    let mut project = Project::read(
        SAMPLE
            .replace("\"2\":42", r#""2":{"dtype":"f64","value":"42"}"#)
            .as_bytes(),
    )
    .unwrap();
    project.graph.nodes.push(onm_core::Node {
        id: "array".into(),
        label: String::new(),
        op: Op::Array,
        inputs: vec!["branch".into()],
        after: vec![],
    });
    project.graph.nodes[2].inputs = vec!["array".into()];
    for jobs in [1, 4] {
        assert_eq!(
            run_project(&project, jobs).unwrap().outputs["output"],
            Value::Array(vec![42.])
        );
    }
}
