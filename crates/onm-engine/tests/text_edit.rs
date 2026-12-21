//! STR-006, STR-008 and STR-009. Unicode text edits and replacement counts.
use onm_core::{
    CaseDirection::{Lower, Upper},
    Diagnostic, Kind, Node, Op, Project, Scalar,
    TrimEdge::{Both, End, Start},
    Value, validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/text_edit.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

fn count(n: u64) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::U64,
        value: n.to_string(),
    })
}

fn replacement(source: &str, needle: &str, new: &str) -> Project {
    let mut p = sample();
    p.graph.nodes.retain(|n| {
        matches!(
            n.id.as_str(),
            "source" | "needle" | "replacement" | "replace" | "replaced" | "count_port" | "count"
        )
    });
    node(&mut p, "replace").inputs[0] = "source".into();
    for (id, value) in [("source", source), ("needle", needle), ("replacement", new)] {
        node(&mut p, id).op = Op::Constant(text(value));
    }
    p
}

fn unary(op: Op, source: String) -> Project {
    let mut p = sample();
    p.graph
        .nodes
        .retain(|n| matches!(n.id.as_str(), "source" | "trim" | "trimmed"));
    node(&mut p, "source").op = Op::Constant(Value::Text(source));
    node(&mut p, "trim").op = op;
    p
}

#[test]
fn example_reopens_and_one_evaluation_supplies_text_and_count() {
    let p = sample();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["trimmed"], text("Straße 測定 測定"));
        assert_eq!(r.outputs["replaced"], text("Straße ABC測 ABC測"));
        assert_eq!(r.outputs["count"], count(2));
        assert_eq!(r.outputs["uppercase"], text("STRASSE ABC測 ABC測"));
        assert_eq!(r.outputs["lowercase"], text("straße abc測 abc測"));
        assert_eq!(r.trace.iter().filter(|m| m.id == "replace").count(), 1);
    }
}

#[test]
fn replacement_is_literal_nonoverlapping_and_never_rescans_insertions() {
    for (source, needle, new, expected, n) in [
        ("aaa", "aa", "X", "Xa", 1),
        ("a", "a", "aa", "aa", 1),
        ("😀測😀", "😀", "", "測", 2),
        ("a.b.", ".", "$1", "a$1b$1", 2),
        ("か\u{3099}が", "が", "X", "か\u{3099}X", 1),
        ("\0測\0", "\0", "!", "!測!", 2),
        ("", "a", "b", "", 0),
        ("A", "a", "b", "A", 0),
        (" a ", "a", "a", " a ", 1),
    ] {
        let out = run_project(&replacement(source, needle, new), 1)
            .unwrap()
            .outputs;
        assert_eq!(out["replaced"], text(expected));
        assert_eq!(out["count"], count(n));
    }
}

#[test]
fn empty_needle_stops_before_either_output_is_read() {
    let p = replacement("測定", "", "x");
    let mut downstream = false;
    let err = debug_project(&p, &mut |e| {
        downstream |= matches!(e.node.op, Op::Port { .. } | Op::Display);
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("EMPTY_NEEDLE", "replace"));
    assert!(!downstream);
}

#[test]
fn unicode_case_conversion_preserves_expansions_and_context() {
    for (direction, source, expected) in [
        (Upper, "Straße", "STRASSE"),
        (Lower, "ABC測", "abc測"),
        (Lower, "İ", "i\u{307}"),
        (Lower, "ΟΣ ΟΣΑ", "ος οσα"),
        (Upper, "か\u{3099}😀", "か\u{3099}😀"),
        (Upper, "", ""),
        (Lower, "", ""),
    ] {
        let p = unary(Op::TextCase { direction }, source.into());
        assert_eq!(
            run_project(&p, 1).unwrap().outputs["trimmed"],
            text(expected)
        );
    }
}

#[test]
fn unicode_trimming_only_removes_requested_edges() {
    for (edge, source, expected) in [
        (Both, "　A B ", "A B"),
        (Start, "　A B ", "A B "),
        (End, "　A B ", "　A B"),
        (Both, "　　", ""),
        (Start, "\t\n　", ""),
        (End, "\u{a0}\r", ""),
        (Both, "\u{85}\u{a0}A　 B\u{2028}\t", "A　 B"),
        (Both, " \u{feff}A\u{200b} ", "\u{feff}A\u{200b}"),
        (Both, "", ""),
    ] {
        let p = unary(Op::TextTrim { edge }, source.into());
        assert_eq!(
            run_project(&p, 1).unwrap().outputs["trimmed"],
            text(expected)
        );
    }
}

fn limit_before_start(p: &Project, id: &str) {
    let mut started = false;
    let err = debug_project(p, &mut |e| {
        started |= e.node.id == id;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("LIMIT", id));
    assert!(!started);
}

#[test]
fn exact_utf8_limit_is_allowed_but_expansions_are_never_truncated() {
    const LIMIT: usize = 16 * 1024 * 1024;
    let block = "😀".repeat(1024);
    let source = "a".repeat(4096);
    {
        let out = run_project(&replacement(&source, "a", &block), 1)
            .unwrap()
            .outputs;
        let Value::Text(s) = &out["replaced"] else {
            panic!()
        };
        assert_eq!(s.len(), LIMIT);
        assert_eq!(out["count"], count(4096));
    }
    limit_before_start(&replacement(&(source + "!"), "a", &block), "replace");
    // U+0390 uppercases to three two-byte scalars.
    let p = unary(Op::TextCase { direction: Upper }, "ΐ".repeat(LIMIT / 6 + 1));
    limit_before_start(&p, "trim");
}

#[test]
fn count_port_is_direct_and_has_u64_type() {
    let mut p = sample();
    node(&mut p, "count_port").op = Op::Port {
        id: "removed".into(),
    };
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("OUTPUT", "count_port")
    );
    let mut p = sample();
    node(&mut p, "count_port").inputs = vec!["trim".into()];
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("OUTPUT", "count_port")
    );
    let mut p = sample();
    node(&mut p, "upper").inputs = vec!["count_port".into()];
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "upper")
    );
}

#[test]
fn edge_and_direction_are_explicit_and_operations_require_v2() {
    for (field, choice) in [("edge", "both"), ("direction", "upper")] {
        let valid = format!(r#"{{"{field}":"{choice}"}}"#);
        for bad in [
            "{}".into(),
            format!(r#"{{"{field}":"other"}}"#),
            format!(r#"{{"{field}":0}}"#),
        ] {
            let raw = EXAMPLE.replace(&valid, &bad);
            assert_eq!(Project::read(raw.as_bytes()).unwrap_err().code, "JSON");
        }
    }
    for id in ["trim", "upper", "replace"] {
        let mut p = sample();
        p.graph.nodes.retain(|n| n.id == "source" || n.id == id);
        node(&mut p, "source").op = Op::Constant(Value::Bool(false));
        node(&mut p, id).inputs.fill("source".into());
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
        p.graph.nodes.retain(|n| n.id == id);
        node(&mut p, id).inputs.clear();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", id)
        );
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", id)
        );
    }
}
