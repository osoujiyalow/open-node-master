//! DBG-010: replay observed transfers only. No project or devices are needed.
#![forbid(unsafe_code)]

use onm_core::{
    GraphRef,
    transfer::{Transfer, TransferTrace, replay},
};
use std::collections::BTreeMap;

fn edge(at_ns: u64, frame: u64, source: &str, target: &str, index: usize) -> Transfer {
    Transfer {
        at_ns,
        frame,
        graph: None,
        source: source.into(),
        target: target.into(),
        index,
    }
}

fn trace(events: Vec<Transfer>) -> TransferTrace {
    TransferTrace {
        run_id: "収録 / Run 1".into(),
        incomplete: false,
        events,
    }
}

fn stamps(times: &[u64]) -> TransferTrace {
    trace(times.iter().map(|&at| edge(at, 1, "a", "b", 0)).collect())
}

#[test]
fn speed_changes_relative_times_but_not_observed_branch_counts() {
    let recorded = trace(vec![
        edge(500, 1, "真", "表示", 0),
        edge(540, 2, "偽", "表示", 0),
        edge(600, 3, "真", "表示", 0),
    ]);
    for (speed, times) in [
        (1.0, [0, 40, 100]),
        (0.5, [0, 80, 200]),
        (2.0, [0, 20, 50]),
        (1.25, [0, 32, 80]),
    ] {
        let result = replay(&recorded, speed).unwrap();
        assert_eq!(result.run_id, recorded.run_id);
        assert!(!result.incomplete);
        assert_eq!(result.at_ns, times);
        assert_eq!(result.counts.len(), 2);
        let counts: BTreeMap<_, _> = result
            .counts
            .iter()
            .map(|e| (e.source.as_str(), e.count))
            .collect();
        assert_eq!(counts, BTreeMap::from([("真", 2_u64), ("偽", 1)]));
    }
}

#[test]
fn edge_identity_includes_graph_version_and_port_but_excludes_frame() {
    let graph = |id: &str, version| {
        Some(GraphRef {
            id: id.into(),
            version,
        })
    };
    let local = |id, version, frame| Transfer {
        graph: graph(id, version),
        ..edge(10, frame, "a", "b", 0)
    };
    let observed = trace(vec![
        edge(10, 0, "a", "b", 0),
        edge(10, 0, "a", "b", 1),
        edge(10, 0, "a", "c", 0),
        edge(10, 0, "x", "b", 0),
        local("本体", 1, 1),
        local("本体", 2, 2),
        local("別", 1, 3),
        local("本体", 1, 4),
        local("本体", 1, 4),
    ]);
    let result = replay(&observed, 1.0).unwrap();
    assert_eq!(result.at_ns, vec![0; 9]);
    assert_eq!(result.counts.len(), 7);
    let counts: BTreeMap<_, _> = result
        .counts
        .iter()
        .map(|e| {
            (
                (
                    e.graph.clone(),
                    e.source.as_str(),
                    e.target.as_str(),
                    e.index,
                ),
                e.count,
            )
        })
        .collect();
    assert_eq!(
        counts,
        BTreeMap::from([
            ((None, "a", "b", 0), 1),
            ((None, "a", "b", 1), 1),
            ((None, "a", "c", 0), 1),
            ((None, "x", "b", 0), 1),
            ((graph("本体", 1), "a", "b", 0), 3),
            ((graph("本体", 2), "a", "b", 0), 1),
            ((graph("別", 1), "a", "b", 0), 1),
        ])
    );
}

#[test]
fn gaps_are_preserved_without_inventing_events_or_unseen_edges() {
    for incomplete in [false, true] {
        let mut empty = trace(vec![]);
        empty.incomplete = incomplete;
        let result = replay(&empty, 1.0).unwrap();
        assert_eq!(result.incomplete, incomplete);
        assert!(result.at_ns.is_empty() && result.counts.is_empty());
    }
    let mut partial = stamps(&[4, 4, 1_000_000_004]);
    partial.incomplete = true;
    let result = replay(&partial, 2.0).unwrap();
    assert!(result.incomplete);
    assert_eq!(result.at_ns, [0, 0, 500_000_000]);
    assert_eq!(result.counts.len(), 1);
    assert_eq!(result.counts[0].count, 3);
}

#[test]
fn subtract_before_scaling_and_keep_integer_nanoseconds_beyond_f64_precision() {
    let end = u64::MAX;
    let adjacent = stamps(&[end - 3, end - 2, end]);
    assert_eq!(replay(&adjacent, 0.5).unwrap().at_ns, [0, 2, 6]);
    let wide = stamps(&[0, (1 << 53) + 1, end]);
    assert_eq!(replay(&wide, 1.0).unwrap().at_ns, [0, (1 << 53) + 1, end]);
    let half = (1_u64 << 63) - 1;
    assert_eq!(
        replay(&stamps(&[0, half]), 0.5).unwrap().at_ns,
        [0, end - 1]
    );
    assert_eq!(
        replay(&stamps(&[0, end - 1]), 2.0).unwrap().at_ns,
        [0, half]
    );
}

#[test]
fn invalid_speeds_reversed_steps_and_overflow_are_not_silently_clamped() {
    for speed in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(replay(&stamps(&[0, 1]), speed).is_err());
    }
    assert!(replay(&stamps(&[0, 3, 2]), 1.0).is_err());
    assert!(replay(&stamps(&[0, 1 << 63]), 0.5).is_err());
    assert!(replay(&stamps(&[0, 1]), f64::MIN_POSITIVE).is_err());
}

#[test]
fn reject_empty_identifiers_even_in_incomplete_traces() {
    for blank in ["", " \t"] {
        let mut invalid = stamps(&[1, 2]);
        invalid.incomplete = true;
        invalid.run_id = blank.into();
        assert!(replay(&invalid, 1.0).is_err());
        invalid.run_id = "run".into();
        invalid.events[1].source = blank.into();
        assert!(replay(&invalid, 1.0).is_err());
        invalid.events[1].source = "a".into();
        invalid.events[1].target = blank.into();
        assert!(replay(&invalid, 1.0).is_err());
        invalid.events[1].target = "b".into();
        invalid.events[1].graph = Some(GraphRef {
            id: blank.into(),
            version: 1,
        });
        assert!(replay(&invalid, 1.0).is_err());
    }
}

#[test]
fn floor_each_absolute_offset_without_accumulating_rounding_error() {
    let recorded = stamps(&[8, 9, 10, 11, 12, 13, 14]);
    assert_eq!(replay(&recorded, 1.5).unwrap().at_ns, [0, 0, 1, 2, 2, 3, 4]);
    assert_eq!(
        replay(&stamps(&[0, u64::MAX]), f64::MAX).unwrap().at_ns,
        [0, 0]
    );
    assert_eq!(
        replay(&stamps(&[5, 5]), f64::from_bits(1)).unwrap().at_ns,
        [0, 0]
    );
    assert!(replay(&stamps(&[5, 6]), f64::from_bits(1)).is_err());
}
