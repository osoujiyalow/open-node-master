//! TYP-011. All internal instants are Unix seconds plus a nonnegative remainder.
use onm_core::TimeEpoch::{Legacy1904, Unix1970};
use onm_core::{
    Diagnostic, Graph, Kind, Node, Op, Project, Scalar, Subgraph, TimeEpoch, Type, Value,
    validate_project,
};
use onm_engine::run_project;

const EXAMPLE: &str = include_str!("../../../examples/timestamp.onm");
const OFFSET: i64 = 2_082_844_800;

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

fn timestamp(seconds: impl ToString, nanos: u32) -> Value {
    Value::Timestamp {
        seconds: seconds.to_string(),
        nanos,
    }
}

fn project(from: TimeEpoch, to: TimeEpoch, seconds: i64, nanos: u32) -> Project {
    let mut p = sample();
    node(&mut p, "sec").op = Op::Constant(scalar(Kind::I64, seconds));
    node(&mut p, "ns").op = Op::Constant(scalar(Kind::U32, nanos));
    node(&mut p, "make").op = Op::Timestamp { epoch: from };
    node(&mut p, "split").op = Op::SplitTimestamp { epoch: to };
    p
}

#[test]
fn saved_example_shifts_seconds_once_each_way_and_keeps_the_fraction() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(r.outputs["instant"].ty(), Type::Timestamp);
        assert_eq!(r.outputs["instant"], timestamp(0, 500_000_000));
        assert_eq!(r.outputs["seconds"], scalar(Kind::I64, OFFSET));
        assert_eq!(r.outputs["nanos"], scalar(Kind::U32, 500_000_000));
        assert_eq!(r.trace.iter().filter(|n| n.id == "split").count(), 1);
    }
}

#[test]
fn floor_representation_and_nanoseconds_survive_each_epoch_pair() {
    for (from, to, input, nanos, unix, external) in [
        (Legacy1904, Unix1970, OFFSET, 0, 0, 0),
        (Unix1970, Legacy1904, 0, 0, 0, OFFSET),
        (Legacy1904, Legacy1904, OFFSET, 0, 0, OFFSET),
        (Unix1970, Unix1970, -1, 500_000_000, -1, -1),
        (Legacy1904, Unix1970, OFFSET - 1, 500_000_000, -1, -1),
        (Unix1970, Legacy1904, -1, 500_000_000, -1, OFFSET - 1),
        (Legacy1904, Legacy1904, -1, 500_000_000, -OFFSET - 1, -1),
        (
            Unix1970,
            Unix1970,
            i64::MAX,
            999_999_999,
            i64::MAX,
            i64::MAX,
        ),
        (Unix1970, Unix1970, i64::MIN, 1, i64::MIN, i64::MIN),
        (
            Legacy1904,
            Unix1970,
            i64::MIN + OFFSET,
            1,
            i64::MIN,
            i64::MIN,
        ),
        (
            Unix1970,
            Legacy1904,
            i64::MAX - OFFSET,
            1,
            i64::MAX - OFFSET,
            i64::MAX,
        ),
    ] {
        let p = project(from, to, input, nanos);
        let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
        let out = run_project(&reopened, 1).unwrap().outputs;
        assert_eq!(out["instant"], timestamp(unix, nanos));
        assert_eq!(out["seconds"], scalar(Kind::I64, external));
        assert_eq!(out["nanos"], scalar(Kind::U32, nanos));
    }
}

#[test]
fn invalid_nanoseconds_never_carry_and_epoch_overflow_never_wraps() {
    for (p, code, id) in [
        (
            project(Unix1970, Unix1970, 0, 1_000_000_000),
            "WAVE_CONFIG",
            "make",
        ),
        (
            project(Legacy1904, Legacy1904, OFFSET, u32::MAX),
            "WAVE_CONFIG",
            "make",
        ),
        (
            project(Legacy1904, Unix1970, i64::MIN + OFFSET - 1, 0),
            "TIME_RANGE",
            "make",
        ),
        (
            project(Unix1970, Legacy1904, i64::MAX - OFFSET + 1, 0),
            "TIME_RANGE",
            "split",
        ),
    ] {
        validate_project(&p).unwrap();
        assert_eq!(run_project(&p, 4).unwrap_err(), Diagnostic::new(code, id));
    }
}

#[test]
fn seconds_and_nanos_are_strictly_typed_and_only_split_exposes_the_port() {
    for (id, dtype) in [
        ("sec", Kind::U64),
        ("sec", Kind::I32),
        ("ns", Kind::I32),
        ("ns", Kind::U64),
    ] {
        let mut p = sample();
        node(&mut p, id).op = Op::Constant(scalar(dtype, 0));
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "make")
        );
    }
    for (port, source) in [("nanos", "make"), ("seconds", "split"), ("other", "split")] {
        let mut p = sample();
        let tap = node(&mut p, "nanos_port");
        tap.op = Op::Port { id: port.into() };
        tap.inputs = vec![source.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "nanos_port")
        );
    }
    let mut p = sample();
    node(&mut p, "split").inputs = vec!["sec".into()];
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "split")
    );
}

#[test]
fn both_nodes_require_an_explicit_epoch_fixed_arity_and_version_two() {
    for (id, op) in [("make", "timestamp"), ("split", "split_timestamp")] {
        for bad in [
            "{}",
            r#"{"epoch":"local"}"#,
            r#"{"epoch":1970}"#,
            r#"{"epoch":null}"#,
        ] {
            let text = EXAMPLE.replace(
                &format!(r#""{op}":{{"epoch":"legacy1904"}}"#),
                &format!(r#""{op}":{bad}"#),
            );
            assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
        }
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

#[test]
fn runtime_instants_are_canonical_and_cannot_be_injected() {
    for seconds in ["-0", "+1", "01", "9223372036854775808"] {
        assert_eq!(timestamp(seconds, 0).check_typed(), Err("TIME_RANGE"));
    }
    assert_eq!(
        timestamp(0, 1_000_000_000).check_typed(),
        Err("WAVE_CONFIG")
    );
    let text = EXAMPLE.replace(
        r#"{"dtype":"i64","value":"2082844800"}"#,
        r#"{"seconds":"0","nanos":0}"#,
    );
    assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    let mut p = sample();
    node(&mut p, "sec").op = Op::Constant(timestamp(0, 0));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "sec")
    );
    let mut p = sample();
    let mut param = node(&mut p, "sec").clone();
    param.op = Op::Param {
        index: 0,
        ty: Type::Timestamp,
        default: None,
    };
    p.subgraphs.push(Subgraph {
        id: "identity".into(),
        version: 1,
        output: "sec".into(),
        exports: vec![],
        stop: None,
        graph: Graph { nodes: vec![param] },
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "sec")
    );
}
