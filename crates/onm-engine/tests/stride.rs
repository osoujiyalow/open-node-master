//! ARR-018. Stride keeps one subsequence. Channel separation preserves all of them.
use onm_core::{
    Diagnostic, Kind, Node, Op, Project, Scalar, Tensor, Value, Vector, validate_project,
};
use onm_engine::{debug_project, run_project};

const EXAMPLE: &str = include_str!("../../../examples/stride.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn vector(values: &[u8]) -> Vector {
    Vector {
        dtype: Kind::U8,
        values: values.iter().map(u8::to_string).collect(),
    }
}

fn tensor(values: &[u8]) -> Value {
    Value::Tensor(Tensor {
        shape: vec![values.len().to_string()],
        data: vector(values),
    })
}

fn controls(p: &mut Project, start: i64, step: u64) {
    for (id, dtype, value) in [
        ("start", Kind::I64, start.to_string()),
        ("step", Kind::U64, step.to_string()),
    ] {
        node(p, id).op = Op::Constant(Value::Typed(Scalar { dtype, value }));
    }
}

fn input(values: &[u8]) -> Project {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Vector(vector(values)));
    node(&mut p, "array").op = Op::Reshape {
        shape: vec![values.len().to_string()],
    };
    p
}

fn channels(count: &str) -> Op {
    Op::TensorChannels {
        count: count.into(),
    }
}

#[test]
fn odd_length_example_keeps_the_tail_in_channel_zero_after_reopen() {
    let p = sample();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(bytes, reopened.to_v2_bytes().unwrap());
    for jobs in [1, 4] {
        let r = run_project(&reopened, jobs).unwrap();
        assert_eq!(r.outputs["sampled"], tensor(&[0, 2, 4]));
        assert_eq!(r.outputs["ch0"], tensor(&[0, 2, 4]));
        assert_eq!(r.outputs["ch1"], tensor(&[1, 3]));
        assert_eq!(r.trace.iter().filter(|m| m.id == "channels").count(), 1);
    }
}

#[test]
fn stride_respects_the_inclusive_start_and_stops_before_addition_overflow() {
    let mut p = input(&[0, 1, 2, 3, 4, 5]);
    for (start, step, expected) in [
        (1, 2, &[1, 3, 5][..]),
        (1, 8, &[1]),
        (1, u64::MAX, &[1]),
        (5, u64::MAX, &[5]),
        (6, 2, &[]),
        (0, 1, &[0, 1, 2, 3, 4, 5]),
    ] {
        controls(&mut p, start, step);
        assert_eq!(
            run_project(&p, 1).unwrap().outputs["sampled"],
            tensor(expected)
        );
    }
    controls(&mut p, 1, 0);
    assert_eq!(
        run_project(&p, 1).unwrap_err(),
        Diagnostic::new("STEP_ZERO", "stride")
    );
    for start in [i64::MIN, -1, 7, i64::MAX] {
        controls(&mut p, start, 2);
        assert_eq!(
            run_project(&p, 4).unwrap_err(),
            Diagnostic::new("INDEX", "stride axis=0")
        );
    }
}

#[test]
fn each_channel_is_the_matching_stride_and_each_sample_is_used_once() {
    let mut p = input(&[0, 1, 2, 3, 4, 5, 6, 7]);
    node(&mut p, "channels").op = channels("3");
    let mut port = node(&mut p, "ch1_port").clone();
    port.id = "ch2_port".into();
    port.op = Op::Port { id: "ch2".into() };
    let mut display = node(&mut p, "ch1").clone();
    display.id = "ch2".into();
    display.inputs = vec![port.id.clone()];
    p.graph.nodes.extend([port, display]);
    for (start, id, expected) in [
        (0, "ch0", &[0, 3, 6][..]),
        (1, "ch1", &[1, 4, 7]),
        (2, "ch2", &[2, 5]),
    ] {
        controls(&mut p, start, 3);
        let out = run_project(&p, 4).unwrap().outputs;
        assert_eq!(out[id], tensor(expected));
        assert_eq!(out["sampled"], out[id]);
    }
}

#[test]
fn empty_channels_exist_even_when_count_exceeds_input_length() {
    let p = input(&[]);
    let out = run_project(&p, 1).unwrap().outputs;
    for id in ["sampled", "ch0", "ch1"] {
        assert_eq!(out[id], tensor(&[]));
    }
    let mut p = input(&[5, 7]);
    node(&mut p, "channels").op = channels("1024");
    node(&mut p, "ch1_port").op = Op::Port {
        id: "ch1023".into(),
    };
    let out = run_project(&p, 4).unwrap().outputs;
    assert_eq!(out["ch0"], tensor(&[5]));
    assert_eq!(out["ch1"], tensor(&[]));
    node(&mut p, "channels").op = channels("1");
    p.graph
        .nodes
        .retain(|n| !matches!(n.id.as_str(), "ch1_port" | "ch1"));
    assert_eq!(run_project(&p, 1).unwrap().outputs["ch0"], tensor(&[5, 7]));
}

#[test]
fn channel_count_is_a_canonical_bounded_decimal_and_ports_have_no_aliases() {
    for count in [
        "",
        "0",
        "02",
        "+2",
        "-2",
        " 2",
        "2.0",
        "18446744073709551616",
        "1025",
        "18446744073709551615",
    ] {
        let mut p = sample();
        node(&mut p, "channels").op = channels(count);
        let code = if matches!(count, "1025" | "18446744073709551615") {
            "LIMIT"
        } else {
            "CHANNEL_COUNT"
        };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new(code, "channels"),
            "{count:?}"
        );
    }
    for id in [
        "ch0",
        "ch2",
        "ch01",
        "ch+1",
        "ch-1",
        "1",
        "CH1",
        "ch",
        "removed",
        "ch18446744073709551616",
    ] {
        let mut p = sample();
        node(&mut p, "ch1_port").op = Op::Port { id: id.into() };
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "ch1_port"),
            "{id}"
        );
    }
    let raw = EXAMPLE.replace(r#""count":"2""#, r#""count":2"#);
    assert_eq!(Project::read(raw.as_bytes()).unwrap_err().code, "JSON");
}

#[test]
fn rank_control_types_arity_and_document_version_are_validated() {
    for id in ["stride", "channels"] {
        let mut p = sample();
        p.graph.nodes.retain(|n| {
            n.id == id || matches!(n.id.as_str(), "source" | "array" | "start" | "step")
        });
        node(&mut p, "array").op = Op::Reshape {
            shape: vec!["1".into(), "5".into()],
        };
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
    for (slot, name) in [(0, "source"), (1, "step"), (2, "start")] {
        let mut p = sample();
        node(&mut p, "stride").inputs[slot] = name.into();
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "stride")
        );
    }
}

#[test]
fn stride_charges_only_the_selected_elements_but_channels_charge_all_outputs() {
    let mut p = sample();
    node(&mut p, "source").op = Op::Constant(Value::Number(f64::MAX));
    node(&mut p, "array").op = Op::TensorFill {
        shape: vec!["110000".into()],
    };
    controls(&mut p, 0, u64::MAX);
    // Decimal storage fits once but not twice. Unwired channels still
    // consume memory even if the primary channel alone would fit.
    p.graph
        .nodes
        .retain(|n| !matches!(n.id.as_str(), "ch1_port" | "ch1"));
    let mut started = false;
    let err = debug_project(&p, &mut |e| {
        started |= e.node.id == "channels";
        Ok(())
    })
    .unwrap_err();
    assert_eq!(err, Diagnostic::new("LIMIT", "channels"));
    assert!(!started);
    p.graph
        .nodes
        .retain(|n| !matches!(n.id.as_str(), "channels" | "ch0"));
    let out = run_project(&p, 1).unwrap().outputs;
    let Value::Tensor(result) = &out["sampled"] else {
        panic!()
    };
    assert_eq!(result.shape, ["1"]);
    assert_eq!(result.data.dtype, Kind::F64);
    assert_eq!(result.data.values, [f64::MAX.to_string()]);
}
