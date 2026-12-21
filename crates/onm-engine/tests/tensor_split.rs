//! ARR-008 and ARR-017. A single evaluation supplies both tensor outputs.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project,
    SplitDirection::{self, Column, Row},
    Tensor, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project, run_project_detailed};

fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/tensor_split.onm")).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn decimals(values: &[u64]) -> Vec<String> {
    values.iter().map(u64::to_string).collect()
}

fn vector(data: &[u64]) -> Vector {
    Vector {
        dtype: Kind::U8,
        values: decimals(data),
    }
}

fn tensor(shape: &[u64], data: &[u64]) -> Value {
    Value::Tensor(Tensor {
        shape: decimals(shape),
        data: vector(data),
    })
}

fn delete(start: i64, count: u64) -> Op {
    Op::TensorDelete {
        start: start.to_string(),
        count: count.to_string(),
    }
}

fn split(direction: SplitDirection, position: i64) -> Op {
    Op::TensorSplit {
        direction,
        position: position.to_string(),
    }
}

#[test]
fn both_ports_survive_reopening_without_repeating_the_producer() {
    let p = sample();
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    assert_eq!(reopened.to_v2_bytes().unwrap(), p.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["remaining"], tensor(&[2], &[1, 4]));
        assert_eq!(r.outputs["deleted"], tensor(&[2], &[2, 3]));
        assert_eq!(r.outputs["remainder"], tensor(&[2, 2], &[1, 3, 4, 6]));
        assert_eq!(r.outputs["removed"], tensor(&[2], &[2, 5]));
        for id in ["delete", "split"] {
            assert_eq!(r.trace.iter().filter(|m| m.id == id).count(), 1);
        }
    }
}

#[test]
fn delete_accepts_an_empty_tail_and_the_complete_range() {
    let mut p = sample();
    let full = tensor(&[4], &[1, 2, 3, 4]);
    let empty = tensor(&[0], &[]);
    node(&mut p, "delete").op = delete(4, 0);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["remaining"], full);
    assert_eq!(out["deleted"], empty);
    node(&mut p, "delete").op = delete(0, 4);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["remaining"], empty);
    assert_eq!(out["deleted"], full);
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(&[])));
    node(&mut p, "array").op = Op::Reshape {
        shape: decimals(&[0]),
    };
    node(&mut p, "delete").op = delete(0, 0);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["remaining"], empty);
    assert_eq!(out["deleted"], empty);
}

#[test]
fn row_selection_and_last_axis_removal_keep_the_matrix_rank() {
    let mut p = sample();
    node(&mut p, "split").op = split(Row, 1);
    let out = run_project(&p, 1).unwrap().outputs;
    assert_eq!(out["remainder"], tensor(&[1, 3], &[1, 2, 3]));
    assert_eq!(out["removed"], tensor(&[3], &[4, 5, 6]));
    for (direction, shape, rest) in [(Row, [1, 6], [0, 6]), (Column, [6, 1], [6, 0])] {
        node(&mut p, "matrix").op = Op::Reshape {
            shape: decimals(&shape),
        };
        node(&mut p, "split").op = split(direction, 0);
        let out = run_project(&p, 1).unwrap().outputs;
        assert_eq!(out["remainder"], tensor(&rest, &[]));
        assert_eq!(out["removed"], tensor(&[6], &[1, 2, 3, 4, 5, 6]));
    }
}

#[test]
fn empty_rows_or_columns_require_no_storage_for_huge_axes() {
    let mut p = sample();
    node(&mut p, "elements").op = Op::Constant(Value::Vector(vector(&[])));
    for (direction, shape, rest, wrong, axis) in [
        (Row, [u64::MAX, 0], [u64::MAX - 1, 0], Column, 1),
        (Column, [0, u64::MAX], [0, u64::MAX - 1], Row, 0),
    ] {
        node(&mut p, "matrix").op = Op::Reshape {
            shape: decimals(&shape),
        };
        node(&mut p, "split").op = split(direction, i64::MAX);
        let out = run_project(&p, 4).unwrap().outputs;
        assert_eq!(out["remainder"], tensor(&rest, &[]));
        assert_eq!(out["removed"], tensor(&[0], &[]));
        node(&mut p, "split").op = split(wrong, 0);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", &format!("split axis={axis}"))
        );
    }
}

#[test]
fn out_of_bounds_diagnostics_never_clamp_the_request() {
    let mut p = sample();
    for (start, count) in [
        (-1, 0),
        (5, 0),
        (4, 1),
        (2, 3),
        (1, u64::MAX),
        (i64::MAX, 0),
    ] {
        node(&mut p, "delete").op = delete(start, count);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", "delete axis=0")
        );
    }
    let mut p = sample();
    for (direction, axis, len) in [(Row, 0, 2), (Column, 1, 3)] {
        for position in [-1, len, i64::MIN, i64::MAX] {
            node(&mut p, "split").op = split(direction, position);
            assert_eq!(
                run_project(&p, 4).unwrap_err(),
                Diagnostic::new("INDEX", &format!("split axis={axis}"))
            );
        }
    }
}

#[test]
fn removed_is_a_direct_rank_one_port_and_not_a_global_alias() {
    for (id, source, code) in [
        ("split", "array", "TYPE"),
        ("delete", "matrix", "TYPE"),
        ("split_port", "matrix", "OUTPUT"),
        ("deleted_port", "split_port", "OUTPUT"),
    ] {
        let mut p = sample();
        node(&mut p, id).inputs = vec![source.into()];
        assert_eq!(validate_project(&p).unwrap_err(), Diagnostic::new(code, id));
    }
    for id in ["deleted_port", "split_port"] {
        let mut p = sample();
        node(&mut p, id).op = Op::Port { id: "other".into() };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", id)
        );
    }
    let mut p = sample();
    node(&mut p, "delete").inputs = vec!["split_port".into()];
    node(&mut p, "delete").op = delete(0, 1);
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["removed"], tensor(&[2], &[2, 5]));
    assert_eq!(out["remaining"], tensor(&[1], &[5]));
    assert_eq!(out["deleted"], tensor(&[1], &[2]));
}

#[test]
fn malformed_configuration_and_legacy_projects_are_rejected() {
    for (id, op, code, axis) in [
        (
            "delete",
            Op::TensorDelete {
                start: "0".into(),
                count: "-1".into(),
            },
            "SHAPE",
            0,
        ),
        (
            "delete",
            Op::TensorDelete {
                start: "9223372036854775808".into(),
                count: "0".into(),
            },
            "INDEX",
            0,
        ),
        (
            "split",
            Op::TensorSplit {
                direction: Column,
                position: "1.5".into(),
            },
            "INDEX",
            1,
        ),
    ] {
        let mut p = sample();
        node(&mut p, id).op = op;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new(code, &format!("{id} axis={axis}"))
        );
        p.graph.nodes.retain(|n| n.id == id);
        node(&mut p, id).inputs.clear();
        p.schema_version = 1;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("VERSION", id)
        );
    }
}

#[test]
fn memory_budget_includes_unwired_secondary_values_and_explicit_port_copies() {
    // f64::MAX has 309 decimal characters. At 110k elements the source and
    // removed output exceed 64 MiB. At 80k only the third copy crosses it.
    for (id, port) in [("delete", "deleted_port"), ("split", "split_port")] {
        for (length, fail_at) in [(110_000, id), (80_000, port)] {
            let mut p = sample();
            p.graph
                .nodes
                .retain(|n| n.id == "source" || n.id == "array" || n.id == id || n.id == fail_at);
            node(&mut p, "source").op = Op::Constant(Value::Number(f64::MAX));
            let (shape, op) = if id == "delete" {
                (vec![length], delete(0, length))
            } else {
                (vec![1, length], split(Row, 0))
            };
            node(&mut p, "array").op = Op::TensorFill {
                shape: decimals(&shape),
            };
            node(&mut p, id).inputs = vec!["array".into()];
            node(&mut p, id).op = op;
            let mut started = Vec::new();
            let err = debug_project(&p, &mut |e| {
                if e.output.is_none() {
                    started.push(e.node.id.clone());
                }
                Ok(())
            })
            .unwrap_err();
            assert_eq!(err, Diagnostic::new("LIMIT", fail_at));
            assert!(!started.iter().any(|s| s == fail_at));
            assert_eq!(started.iter().any(|s| s == id), fail_at == port);
        }
    }
}

#[test]
fn ordinary_call_exports_can_still_be_named_removed() {
    let p = Project::read(
        br#"{
        "schema_version":1,
        "graph":{"nodes":[
            {"id":"call","op":{"call":{"id":"reading","version":1}}},
            {"id":"port","op":{"port":{"id":"removed"}},"inputs":["call"]},
            {"id":"out","op":"display","inputs":["port"]}
        ]},
        "subgraphs":[{"id":"reading","version":1,"output":"main","exports":["removed"],
            "graph":{"nodes":[
                {"id":"main","op":{"constant":1}},
                {"id":"removed","op":{"constant":false}}
            ]}
        }],
        "layout":{}
    }"#,
    )
    .unwrap();
    assert_eq!(
        run_project(&p, 1).unwrap().outputs["out"],
        Value::Bool(false)
    );
}

#[test]
fn sibling_calls_keep_both_local_split_results_separate() {
    let mut p = sample();
    // Both calls finish before the parent reads either export. The local
    // producer and port have identical IDs across the two invocation frames.
    let library=Project::read(br#"{
        "schema_version":2,
        "graph":{"nodes":[]},
        "subgraphs":[{"id":"partition","version":1,"output":"cut","exports":["removed"],
            "graph":{"nodes":[
                {"id":"input","op":{"param":{"index":0,"ty":{"tensor":{"dtype":"u8","rank":2}}}}},
                {"id":"cut","op":{"tensor_split":{"direction":"column","position":"1"}},"inputs":["input"]},
                {"id":"removed","op":{"port":{"id":"removed"}},"inputs":["cut"]}
            ]}
        }],
        "layout":{}
    }"#).unwrap();
    p.subgraphs = library.subgraphs;
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(&[9, 8, 7, 6])));
    node(&mut p, "array").op = Op::Reshape {
        shape: decimals(&[2, 2]),
    };
    let callee = p.subgraphs[0].key();
    for id in ["delete", "split"] {
        node(&mut p, id).op = Op::Call(callee.clone());
    }
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["remaining"], tensor(&[2, 1], &[9, 7]));
        assert_eq!(r.outputs["deleted"], tensor(&[2], &[8, 6]));
        assert_eq!(r.outputs["remainder"], tensor(&[2, 2], &[1, 3, 4, 6]));
        assert_eq!(r.outputs["removed"], tensor(&[2], &[2, 5]));
        for site in ["delete", "split"] {
            let path = format!("{site}/partition@1/cut");
            assert_eq!(r.trace.iter().filter(|m| m.id == path).count(), 1);
        }
    }
}

#[test]
fn detailed_execution_preserves_both_independent_invalid_ranges() {
    let mut p = sample();
    node(&mut p, "delete").op = delete(4, 1);
    node(&mut p, "split").op = split(Column, 3);
    let mut related = vec![Diagnostic::new("INDEX", "split axis=1")];
    for mixed in [false, true] {
        if mixed {
            // An ordinary failing lookup shares the level with both two-output nodes.
            let mut lookup = node(&mut p, "delete").clone();
            lookup.id = "read".into();
            lookup.op = Op::NdIndex {
                indices: vec![Some("4".into())],
            };
            p.graph.nodes.push(lookup);
            related.insert(0, Diagnostic::new("INDEX", "read axis=0"));
        }
        // Scheduler order must not depend on the document order.
        p.graph.nodes.reverse();
        for jobs in [1, 4] {
            let err = run_project_detailed(&p, jobs).unwrap_err();
            assert_eq!(err.primary, Diagnostic::new("INDEX", "delete axis=0"));
            assert_eq!(err.related, related);
            assert_eq!(run_project(&p, jobs).unwrap_err(), err.primary);
        }
    }
}
