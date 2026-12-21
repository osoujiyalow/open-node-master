//! ARR-012 and STR-005. A missing match is distinct from an index of zero.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Value, Vector, validate_project};
use onm_engine::{run_project, run_project_detailed};

const EXAMPLE: &str = include_str!("../../../examples/find.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn scalar(dtype: Kind, value: &str) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: value.into(),
    })
}

fn result(index: Option<u64>) -> Value {
    Value::IndexOption {
        index: index.map(|i| i.to_string()),
    }
}

fn array_find(dtype: Kind, items: &[&str], needle: Value, start: i64) -> Result<Value, Diagnostic> {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(Vector {
        dtype,
        values: items.iter().map(|v| v.to_string()).collect(),
    }));
    node(&mut p, "array").op = Op::Reshape {
        shape: vec![items.len().to_string()],
    };
    node(&mut p, "value").op = Op::Constant(needle);
    node(&mut p, "start").op = Op::Constant(scalar(Kind::I64, &start.to_string()));
    Ok(run_project(&p, 1)?.outputs.remove("array_index").unwrap())
}

fn text_find(text: &str, needle: &str, start: u64) -> Result<Value, Diagnostic> {
    let mut p = sample();
    p.graph.nodes.retain(|n| {
        matches!(
            n.id.as_str(),
            "text" | "needle" | "from" | "find_text" | "text_index"
        )
    });
    node(&mut p, "text").op = Op::Constant(Value::Text(text.into()));
    node(&mut p, "needle").op = Op::Constant(Value::Text(needle.into()));
    node(&mut p, "from").op = Op::Constant(scalar(Kind::U64, &start.to_string()));
    Ok(run_project(&p, 1)?.outputs.remove("text_index").unwrap())
}

#[test]
fn reopened_example_reports_scalar_positions_and_absence_in_both_worker_modes() {
    let p = sample();
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), reopened.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let out = run_project(&reopened, jobs).unwrap().outputs;
        assert_eq!(out["array_index"], result(Some(2)));
        assert_eq!(out["text_index"], result(Some(3)));
        assert_eq!(out["missing"], result(None));
    }
}

#[test]
fn array_start_is_inclusive_and_only_the_exact_end_is_allowed() {
    let find = |items: &[&str], value: &str, start| {
        array_find(Kind::U8, items, scalar(Kind::U8, value), start)
    };
    assert_eq!(find(&["4", "2", "4"], "4", 3).unwrap(), result(None));
    assert_eq!(find(&[], "4", 0).unwrap(), result(None));
    for (needle, start, expected) in [("7", 0, Some(0)), ("7", 1, Some(1)), ("8", 0, None)] {
        assert_eq!(find(&["7", "7"], needle, start).unwrap(), result(expected));
    }
    for start in [i64::MIN, -1, 3, i64::MAX] {
        assert_eq!(
            find(&["7", "7"], "7", start),
            Err(Diagnostic::new("INDEX", "find_array axis=0"))
        );
    }
}

#[test]
fn numerical_equality_compares_stored_values_without_display_rounding() {
    let find = |value| {
        array_find(
            Kind::F64,
            &["0.30000000000000004", "-0.0"],
            Value::Number(value),
            0,
        )
        .unwrap()
    };
    assert_eq!(find(0.3), result(None));
    assert_eq!(find(0.30000000000000004), result(Some(0)));
    assert_eq!(find(0.), result(Some(1)));
    assert_eq!(
        array_find(Kind::F32, &["16777217"], scalar(Kind::F32, "16777216"), 0).unwrap(),
        result(Some(0))
    );
    let max = "18446744073709551615";
    assert_eq!(
        array_find(
            Kind::U64,
            &["18446744073709551614", max],
            scalar(Kind::U64, max),
            0
        )
        .unwrap(),
        result(Some(1))
    );
}

#[test]
fn literal_search_counts_scalars_and_never_normalizes_or_interprets_patterns() {
    for (text, needle, start, expected) in [
        ("😀aあa", "a", 0, Some(1)),
        ("😀aあa", "a", 2, Some(3)),
        ("😀aあa", "a", 4, None),
        ("😀aあa", "😀a", 0, Some(0)),
        ("A.B", ".", 0, Some(1)),
        ("abc", ".", 0, None),
        ("e\u{301}é", "é", 0, Some(2)),
        ("é", "e\u{301}", 0, None),
        ("か\u{3099}日", "\u{3099}日", 1, Some(1)),
        ("あああ", "ああ", 1, Some(1)),
        ("", "a", 0, None),
        ("a\0b", "\0", 0, Some(1)),
    ] {
        assert_eq!(
            text_find(text, needle, start).unwrap(),
            result(expected),
            "{text:?} {needle:?}"
        );
    }
    for start in [5, u64::MAX] {
        assert_eq!(
            text_find("😀aあa", "a", start),
            Err(Diagnostic::new("INDEX", "find_text"))
        );
    }
    assert_eq!(
        text_find("😀aあa", "", 0),
        Err(Diagnostic::new("EMPTY_NEEDLE", "find_text"))
    );
}

#[test]
fn two_bad_positions_keep_their_distinct_diagnostics() {
    let mut p = sample();
    node(&mut p, "start").op = Op::Constant(scalar(Kind::I64, "-1"));
    node(&mut p, "from").op = Op::Constant(scalar(Kind::U64, "5"));
    // Align both operations at the same level while keeping them independent.
    node(&mut p, "find_text").after.push("array".into());
    for jobs in [1, 4] {
        let err = run_project_detailed(&p, jobs).unwrap_err();
        assert_eq!(err.primary, Diagnostic::new("INDEX", "find_array axis=0"));
        assert_eq!(err.related, [Diagnostic::new("INDEX", "find_text")]);
    }
}

#[test]
fn optional_indices_cannot_be_forged_as_constants_or_used_as_numbers() {
    for (value, json) in [
        (result(None), r#"{"index":null}"#),
        (result(Some(0)), r#"{"index":"0"}"#),
    ] {
        let mut p = sample();
        node(&mut p, "value").op = Op::Constant(value);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "value")
        );
        let raw = r#"{"schema_version":2,"graph":{"nodes":[
            {"id":"fake","op":{"constant":PAYLOAD}}
        ]},"subgraphs":[],"layout":{}}"#
            .replace("PAYLOAD", json);
        assert_eq!(Project::read(raw.as_bytes()).unwrap_err().code, "JSON");
    }
    let mut p = sample();
    node(&mut p, "find_end").inputs[2] = "find_text".into();
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "find_end")
    );
}

#[test]
fn search_requires_rank_one_matching_types_correct_start_and_version_two() {
    let mut p = sample();
    node(&mut p, "array").op = Op::Reshape {
        shape: vec!["1".into(), "3".into()],
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "find_array")
    );
    for (id, slot, source) in [
        ("find_array", 0, "source"),
        ("find_array", 1, "start"),
        ("find_array", 2, "from"),
        ("find_text", 0, "array"),
        ("find_text", 1, "value"),
        ("find_text", 2, "start"),
    ] {
        let mut p = sample();
        node(&mut p, id).inputs[slot] = source.into();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
    }
    for id in ["find_text", "find_array"] {
        let mut p = sample();
        node(&mut p, id).inputs.pop();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", id)
        );
        p.graph.nodes.retain(|n| n.id == id);
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", id)
        );
    }
}
