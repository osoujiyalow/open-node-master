//! TYP-016. Set membership compares the stored values across decimal spellings.
use onm_core::{
    Graph, Kind, Node, Op, Project, Scalar, Subgraph, Type, Value, Vector, validate_project,
};
use onm_engine::run_project;

const EXAMPLE: &str = include_str!("../../../examples/set.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn scalar(dtype: Kind, value: impl ToString) -> Value {
    Value::Typed(Scalar {
        dtype,
        value: value.to_string(),
    })
}

fn vector(dtype: Kind, raw: &[&str]) -> Vector {
    Vector {
        dtype,
        values: raw.iter().map(|x| x.to_string()).collect(),
    }
}

fn one_query() -> Project {
    let mut p = sample();
    p.graph.nodes.retain(|n| {
        !matches!(
            n.id.as_str(),
            "two" | "three" | "check2" | "check3" | "has2" | "has3"
        )
    });
    p
}

fn integers(dtype: Kind, raw: &[&str], query: &str) -> Project {
    let mut p = one_query();
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(dtype, raw)));
    node(&mut p, "array").op = Op::Reshape {
        shape: vec![raw.len().to_string()],
    };
    node(&mut p, "one").op = Op::Constant(scalar(dtype, query));
    p
}

fn booleans(raw: &[bool], query: bool) -> Project {
    let mut p = one_query();
    p.graph.nodes.retain(|n| n.id != "source");
    let array = node(&mut p, "array");
    array.inputs.clear();
    array.op = Op::BoolTensor {
        shape: vec![raw.len().to_string()],
        values: raw.to_vec(),
    };
    node(&mut p, "one").op = Op::Constant(Value::Bool(query));
    p
}

#[test]
fn saved_set_example_counts_distinct_values_and_answers_all_three_queries() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(
            r.outputs["set"],
            Value::Set {
                set: vector(Kind::I32, &["1", "2"])
            }
        );
        assert_eq!(r.outputs["size"], scalar(Kind::U64, 2));
        assert_eq!(r.outputs["has1"], Value::Bool(true));
        assert_eq!(r.outputs["has2"], Value::Bool(true));
        assert_eq!(r.outputs["has3"], Value::Bool(false));
        assert_eq!(r.trace.iter().filter(|m| m.id == "make").count(), 1);
    }
}

#[test]
fn integer_sets_are_sorted_numerically_and_canonical_for_every_width() {
    use Kind::*;
    for dtype in [I8, I16, I32, I64, U8, U16, U32, U64] {
        let p = integers(dtype, &["10", "02", "+2", "0", "000", "010"], "+002");
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["set"].ty(), Type::Set(dtype));
        assert_eq!(
            out["set"],
            Value::Set {
                set: vector(dtype, &["0", "2", "10"])
            }
        );
        assert_eq!(out["size"], scalar(U64, 3));
        assert_eq!(out["has1"], Value::Bool(true));
        let empty = run_project(&integers(dtype, &[], "0"), 1).unwrap().outputs;
        assert_eq!(
            empty["set"],
            Value::Set {
                set: vector(dtype, &[])
            }
        );
        assert_eq!(empty["size"], scalar(U64, 0));
        assert_eq!(empty["has1"], Value::Bool(false));
    }
}

#[test]
fn wide_integers_remain_distinct_even_when_they_round_to_one_float() {
    let max = "18446744073709551615";
    let prev = "18446744073709551614";
    let p = integers(Kind::U64, &[max, prev, max], "18446744073709551613");
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(
        out["set"],
        Value::Set {
            set: vector(Kind::U64, &[prev, max])
        }
    );
    assert_eq!(out["has1"], Value::Bool(false));
    let min = "-9223372036854775808";
    let p = integers(Kind::I64, &["-0", "-2", min, "-10", "0", min], min);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(
        out["set"],
        Value::Set {
            set: vector(Kind::I64, &[min, "-10", "-2", "0"])
        }
    );
    assert_eq!(out["has1"], Value::Bool(true));
}

#[test]
fn bool_sets_support_empty_singleton_and_both_members() {
    for (raw, expected) in [
        (&[][..], &[][..]),
        (&[false, false], &[false]),
        (&[true], &[true]),
        (&[true, false, true, false], &[false, true]),
    ] {
        for query in [false, true] {
            let out = run_project(&booleans(raw, query), 4).unwrap().outputs;
            assert_eq!(out["set"].ty(), Type::BoolSet);
            assert_eq!(
                out["set"],
                Value::BoolSet {
                    bool_set: expected.to_vec()
                }
            );
            assert_eq!(out["size"], scalar(Kind::U64, expected.len()));
            assert_eq!(out["has1"], Value::Bool(expected.contains(&query)));
        }
    }
}

fn rejects(p: &Project, code: &str, id: &str) {
    let err = validate_project(p).unwrap_err();
    assert_eq!((err.code, err.node.as_str()), (code, id));
}

#[test]
fn no_float_set_rank_coercion_or_cross_type_membership() {
    for dtype in [Kind::F32, Kind::F64] {
        rejects(&integers(dtype, &["1"], "1"), "TYPE", "make");
    }
    let mut p = sample();
    node(&mut p, "array").op = Op::Reshape {
        shape: vec!["1".into(), "3".into()],
    };
    rejects(&p, "TYPE", "make");
    let mut p = booleans(&[true], true);
    node(&mut p, "array").op = Op::BoolTensor {
        shape: vec!["1".into(), "1".into()],
        values: vec![true],
    };
    rejects(&p, "TYPE", "make");
    for query in [
        Value::Bool(true),
        scalar(Kind::U32, 1),
        scalar(Kind::I64, 1),
    ] {
        let mut p = sample();
        node(&mut p, "one").op = Op::Constant(query);
        rejects(&p, "TYPE", "check1");
    }
    let mut p = booleans(&[true], true);
    node(&mut p, "one").op = Op::Constant(scalar(Kind::U8, 1));
    rejects(&p, "TYPE", "check1");
    let mut p = sample();
    node(&mut p, "count").inputs = vec!["array".into()];
    rejects(&p, "TYPE", "count");
}

#[test]
fn set_operations_have_fixed_arity_and_require_version_two() {
    for id in ["make", "count", "check1"] {
        let mut p = sample();
        node(&mut p, id).inputs.pop();
        rejects(&p, "ARITY", id);
        p.graph.nodes.retain(|n| n.id == id);
        p.schema_version = 1;
        rejects(&p, "VERSION", id);
    }
}

#[test]
fn unchecked_set_literals_and_parameters_are_not_allowed() {
    for (raw, value) in [
        (
            r#"{"set":{"dtype":"i32","values":["1"]}}"#,
            Value::Set {
                set: vector(Kind::I32, &["1"]),
            },
        ),
        (
            r#"{"bool_set":[true]}"#,
            Value::BoolSet {
                bool_set: vec![true],
            },
        ),
    ] {
        let text = EXAMPLE.replace(r#"{"dtype":"i32","values":["2","1","2"]}"#, raw);
        assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
        let mut p = sample();
        let ty = value.ty();
        node(&mut p, "source").op = Op::Constant(value);
        rejects(&p, "TYPE", "source");
        let mut p = sample();
        let mut param = node(&mut p, "source").clone();
        param.op = Op::Param {
            index: 0,
            ty,
            default: None,
        };
        p.subgraphs.push(Subgraph {
            id: "identity".into(),
            version: 1,
            output: "source".into(),
            exports: vec![],
            stop: None,
            graph: Graph { nodes: vec![param] },
        });
        rejects(&p, "TYPE", "source");
    }
}
