//! NUM-021 — simulation draws with explicit, reproducible SplitMix64 v1 state.
use onm_core::{Diagnostic, Kind, Node, Op, Project, Scalar, Value, validate_project};
use onm_engine::{debug_project, random_uniform, run_project};

const EXAMPLE: &str = include_str!("../../../examples/random_uniform.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn seed(n: u64) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::U64,
        value: n.to_string(),
    })
}

fn checkpoint(n: u64) -> Value {
    Value::RngState {
        method: "splitmix64".into(),
        version: 1,
        state: n.to_string(),
    }
}

fn bits(sample: &Value) -> u64 {
    let Value::Number(x) = sample else {
        panic!("expected f64")
    };
    assert!((0.0..1.0).contains(x));
    x.to_bits()
}

fn stream(mut input: Value, n: usize) -> (Vec<u64>, Value) {
    let mut sequence = Vec::with_capacity(n);
    for _ in 0..n {
        let (value, next) = random_uniform(&input).unwrap();
        sequence.push(bits(&value));
        input = next;
    }
    (sequence, input)
}

#[test]
fn fixed_vectors_distinguish_the_saved_counter_from_the_mixed_word() {
    // Independently calculated IEEE-754 results using the high 53 bits.
    for (initial, expected, next) in [
        (0, 0x3fec_4415_072f_63b9, 11_400_714_819_323_198_485),
        (42, 0x3fe7_bae6_44c5_fd6d, 11_400_714_819_323_198_527),
        (u64::MAX, 0x3fec_9b2e_2ee3_6ca5, 11_400_714_819_323_198_484),
    ] {
        let (value, state) = random_uniform(&seed(initial)).unwrap();
        assert_eq!(bits(&value), expected);
        assert_eq!(state, checkpoint(next));
        assert_eq!(
            random_uniform(&checkpoint(initial)).unwrap(),
            (value, state)
        );
    }
}

#[test]
fn direct_and_saved_state_paths_match_across_workers_and_repeated_runs() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4, 1] {
        let r = run_project(&p, jobs).unwrap();
        assert_eq!(bits(&r.outputs["sample"]), 0x3fec_4415_072f_63b9);
        assert_eq!(
            r.outputs["next_state"],
            checkpoint(11_400_714_819_323_198_485)
        );
        for id in ["direct", "resumed"] {
            assert_eq!(bits(&r.outputs[id]), 0x3fdb_9e27_9aa8_6e58);
        }
        assert_eq!(r.outputs["same"], Value::Bool(true));
        assert_eq!(r.trace.iter().filter(|m| m.id == "first").count(), 1);
    }
}

#[test]
fn independent_1000_draws_match_and_a_reopened_checkpoint_replays_the_second_half() {
    let (expected, end) = stream(seed(0), 1000);
    let (independent, second_end) = stream(seed(0), 1000);
    assert_eq!(independent, expected);
    assert_eq!(end, second_end);
    assert_eq!(end, checkpoint(626_981_770_695_586_312));

    let (prefix, at_500) = stream(seed(0), 500);
    assert_eq!(prefix, expected[..500]);
    assert_eq!(at_500, checkpoint(313_490_885_347_793_156));
    let Value::RngState {
        method,
        version,
        state,
    } = at_500
    else {
        panic!()
    };
    let mut p = sample();
    node(&mut p, "saved").op = Op::RngState {
        method,
        version,
        state,
    };
    // Expose the state after the first resumed draw for the remaining 499.
    node(&mut p, "state_port").inputs = vec!["restart".into()];
    let reopened = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
    let mut out = run_project(&reopened, 4).unwrap().outputs;
    assert_eq!(bits(&out["resumed"]), expected[500]);
    assert_eq!(bits(&out["direct"]), expected[501]);
    let (tail, resumed_end) = stream(out.remove("next_state").unwrap(), 499);
    assert_eq!(tail, expected[501..]);
    assert_eq!(resumed_end, end);
}

#[test]
fn invalid_checkpoints_are_rejected_without_running_fallback_draws() {
    for (method, version, state) in [
        ("other", 1, "0"),
        ("splitmix64", 0, "0"),
        ("splitmix64", 2, "0"),
        ("splitmix64", 1, ""),
        ("splitmix64", 1, "+1"),
        ("splitmix64", 1, "01"),
        ("splitmix64", 1, "-1"),
        ("splitmix64", 1, "18446744073709551616"),
    ] {
        let value = Value::RngState {
            method: method.into(),
            version,
            state: state.into(),
        };
        assert_eq!(random_uniform(&value), Err("RNG_STATE"));
        let mut p = sample();
        node(&mut p, "saved").op = Op::RngState {
            method: method.into(),
            version,
            state: state.into(),
        };
        let mut visited = false;
        let failure = debug_project(&p, &mut |_| {
            visited = true;
            Ok(())
        })
        .unwrap_err();
        assert_eq!(failure, Diagnostic::new("RNG_STATE", "saved"));
        assert!(!visited);
    }
}

#[test]
fn only_a_u64_seed_or_a_checked_state_can_drive_the_generator() {
    for bad in [
        Value::Number(0.),
        Value::Typed(Scalar {
            dtype: Kind::I64,
            value: "0".into(),
        }),
        Value::Text("0".into()),
    ] {
        assert_eq!(random_uniform(&bad), Err("TYPE"));
        let mut p = sample();
        node(&mut p, "seed").op = Op::Constant(bad);
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("TYPE", "first")
        );
    }
    let mut p = sample();
    node(&mut p, "seed").op = Op::Constant(checkpoint(0));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "seed")
    );
    for raw in [
        EXAMPLE.replace(
            r#""state":"11400714819323198485""#,
            r#""state":11400714819323198485"#,
        ),
        EXAMPLE.replace(r#""rng_state":"#, r#""constant":"#),
    ] {
        assert_eq!(Project::read(raw.as_bytes()).unwrap_err().code, "JSON");
    }
}

#[test]
fn version_arity_and_state_port_validation_are_explicit() {
    for (port, source) in [("state", "seed"), ("state", "saved"), ("other", "first")] {
        let mut p = sample();
        node(&mut p, "state_port").op = Op::Port { id: port.into() };
        node(&mut p, "state_port").inputs = vec![source.into()];
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new("OUTPUT", "state_port")
        );
    }
    for id in ["first", "saved"] {
        let mut p = sample();
        p.graph.nodes.retain(|n| n.id == id || n.id == "seed");
        let inputs = &mut node(&mut p, id).inputs;
        if id == "first" {
            inputs.clear();
        } else {
            inputs.push("seed".into());
        }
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
