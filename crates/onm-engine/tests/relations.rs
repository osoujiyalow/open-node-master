//! LOG-001 through LOG-006. Numeric relations use one lossless common type.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Value, validate_project};
use onm_engine::run_project;
use std::cmp::Ordering::{self, Equal, Greater, Less};

const COMPARISONS: [&str; 6] = ["eq", "ne", "gt", "lt", "ge", "le"];

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/relations.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn number(dtype: Kind, value: &str) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: value.into(),
    })
}

fn operands(a: Value, b: Value) -> Project {
    let mut p = sample();
    node(&mut p, "left").op = Op::Constant(a);
    node(&mut p, "right").op = Op::Constant(b);
    p
}

fn check_relations(p: &Project, order: Ordering, jobs: usize) {
    let out = run_project(p, jobs).unwrap().outputs;
    for (id, expected) in [
        ("same", order == Equal),
        ("different", order != Equal),
        ("above", order == Greater),
        ("below", order == Less),
        ("at_least", order != Less),
        ("at_most", order != Greater),
    ] {
        assert_eq!(out[id], Value::Bool(expected), "{id}");
    }
}

#[test]
fn mixed_signed_example_keeps_every_relation_after_canonical_save() {
    let p = sample();
    check_relations(&p, Equal, 1);
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(reopened.to_v2_bytes().unwrap(), bytes);
    check_relations(&reopened, Equal, 4);
}

#[test]
fn finite_relations_are_exact_and_treat_signed_zeros_as_equal() {
    use Value::Number;
    for (left, right, order) in [
        (Number(-0.), Number(0.), Equal),
        (Number(-3.), Number(-3.), Equal),
        (Number(-2.), Number(-3.), Greater),
        (Number(5.), Number(4.), Greater),
        (Number(3.), Number(4.), Less),
        (Number(0.3), Number(0.30000000000000004), Less),
        (number(Kind::I8, "-1"), number(Kind::U8, "1"), Less),
        (
            number(Kind::U64, "9007199254740993"),
            number(Kind::U64, "9007199254740992"),
            Greater,
        ),
        (
            number(Kind::F32, "16777217"),
            number(Kind::I32, "16777217"),
            Less,
        ),
    ] {
        check_relations(&operands(left.clone(), right.clone()), order, 1);
        check_relations(&operands(right, left), order.reverse(), 4);
    }
}

fn isolate(mut p: Project, id: &str) -> Project {
    p.graph
        .nodes
        .retain(|n| n.id == "left" || n.id == "right" || n.id == id || n.inputs == [id]);
    p
}

#[test]
fn promotion_is_based_on_full_type_ranges_even_for_small_values() {
    for id in COMPARISONS {
        for b in [Value::Number(7.), number(Kind::U64, "7")] {
            let p = isolate(operands(number(Kind::I64, "7"), b), id);
            assert_eq!(
                validate_project(&p).unwrap_err(),
                Diagnostic::new("PROMOTION", id)
            );
        }
    }
}

fn equality_only(mut p: Project) -> Project {
    p.graph.nodes.retain(|n| {
        matches!(
            n.id.as_str(),
            "left" | "right" | "eq" | "ne" | "same" | "different"
        )
    });
    p
}

fn check_equality(p: &Project, same: bool) {
    let out = run_project(p, 2).unwrap().outputs;
    assert_eq!(out["same"], Value::Bool(same));
    assert_eq!(out["different"], Value::Bool(!same));
}

#[test]
fn boolean_and_text_equality_use_exact_values_without_normalization() {
    use Value::{Bool, Text};
    for (a, b, same) in [
        (Bool(false), Bool(false), true),
        (Bool(true), Bool(false), false),
        (Text("測定😀".into()), Text("測定😀".into()), true),
        (Text("が".into()), Text("か\u{3099}".into()), false),
        (Text("e\u{301}".into()), Text("é".into()), false),
        (Text("Stop".into()), Text("stop".into()), false),
    ] {
        check_equality(&equality_only(operands(a, b)), same);
    }
    for id in ["eq", "ne"] {
        let p = isolate(operands(Bool(false), Value::Number(0.)), id);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", id)
        );
    }
    for id in ["gt", "lt", "ge", "le"] {
        for x in [Bool(false), Text("a".into())] {
            let p = isolate(operands(x.clone(), x), id);
            assert_eq!(
                validate_project(&p).unwrap_err(),
                Diagnostic::new("TYPE", id)
            );
        }
    }
}

#[test]
fn optional_search_results_distinguish_zero_absence_and_other_positions() {
    let mut p = equality_only(sample());
    p.graph
        .nodes
        .retain(|n| !matches!(n.id.as_str(), "left" | "right"));
    let searches = Project::read(include_bytes!("../../../examples/find.onm")).unwrap();
    p.graph.nodes.extend(searches.graph.nodes);
    node(&mut p, "needle").op = Op::Constant(Value::Text("😀".into()));
    for id in ["eq", "ne"] {
        node(&mut p, id).inputs = vec!["find_array".into(), "find_text".into()];
    }
    for (start, from, same) in [
        (0, 0, true),
        (1, 0, false),
        (0, 4, false),
        (3, 0, false),
        (3, 4, true),
    ] {
        node(&mut p, "start").op = Op::Constant(number(Kind::I64, &start.to_string()));
        node(&mut p, "from").op = Op::Constant(number(Kind::U64, &from.to_string()));
        check_equality(&p, same);
    }
    node(&mut p, "eq").op = Op::Less;
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "eq")
    );
}

#[test]
fn legacy_greater_keeps_strict_semantics_and_new_binary_ops_require_v2() {
    for id in COMPARISONS {
        let mut p = isolate(operands(Value::Number(5.), Value::Number(5.)), id);
        p.schema_version = 1;
        if id == "gt" {
            assert_eq!(
                run_project(&p, 1).unwrap().outputs["above"],
                Value::Bool(false)
            );
            node(&mut p, "right").op = Op::Constant(Value::Number(4.));
            assert_eq!(
                run_project(&p, 1).unwrap().outputs["above"],
                Value::Bool(true)
            );
        } else {
            assert_eq!(
                validate_project(&p).unwrap_err(),
                Diagnostic::new("VERSION", id)
            );
        }
        p.schema_version = 2;
        node(&mut p, id).inputs.pop();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("ARITY", id)
        );
    }
}
