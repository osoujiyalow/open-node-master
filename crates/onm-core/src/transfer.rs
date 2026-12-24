//! DBG-010. Replay observed wire transfers without evaluating a graph.
use crate::{Diagnostic, GraphRef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferTrace {
    pub run_id: String,
    pub incomplete: bool,
    pub events: Vec<Transfer>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transfer {
    pub at_ns: u64,
    pub graph: Option<GraphRef>,
    pub source: String,
    pub target: String,
    /// Zero-based input slot on the target.
    pub index: usize,
    pub frame: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replay {
    pub run_id: String,
    pub incomplete: bool,
    pub counts: Vec<EdgeCount>,
    /// Relative times in event order, including simultaneous transfers.
    pub at_ns: Vec<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeCount {
    pub graph: Option<GraphRef>,
    pub source: String,
    pub target: String,
    pub index: usize,
    pub count: u64,
}

// Floor elapsed / speed without converting a u64 timestamp to f64. For a
// normal speed, speed = significand * 2^shift. Even at u64::MAX, any result
// that fits in u64 requires at most 64 + 53 bits in the shifted numerator.
fn scaled_ns(elapsed: u64, speed: f64) -> Option<u64> {
    if elapsed == 0 {
        return Some(0);
    }
    let bits = speed.to_bits();
    let exponent = (bits >> 52) as i32;
    if exponent == 0 {
        // Every positive subnormal overflows for any positive elapsed time.
        return None;
    }
    let implicit = 1_u64 << 52;
    let significand = implicit | (bits & (implicit - 1));
    let shift = exponent - 1023 - 52;
    if shift >= 0 {
        return Some(elapsed.checked_shr(shift as u32).unwrap_or(0) / significand);
    }
    let numerator = u128::from(elapsed);
    let left = shift.unsigned_abs();
    if left > numerator.leading_zeros() {
        return None;
    }
    u64::try_from((numerator << left) / u128::from(significand)).ok()
}

/// Aggregate observed edges across frames in graph, source, target and slot
/// order. An incomplete trace is never padded with inferred transfers.
pub fn replay(trace: &TransferTrace, speed: f64) -> Result<Replay, Diagnostic> {
    if !speed.is_finite() || speed <= 0.0 {
        return Err(Diagnostic::new("ARGUMENT", "speed"));
    }
    if trace.run_id.trim().is_empty() {
        return Err(Diagnostic::new("ARGUMENT", "run_id"));
    }
    let start = trace.events.first().map_or(0, |e| e.at_ns);
    let mut previous = start;
    let mut counts = BTreeMap::new();
    let mut at_ns = Vec::with_capacity(trace.events.len());
    for (i, event) in trace.events.iter().enumerate() {
        let invalid = || Diagnostic::new("ARGUMENT", &format!("transfer_{i}"));
        if event.at_ns < previous
            || event.source.trim().is_empty()
            || event.target.trim().is_empty()
            || event.graph.as_ref().is_some_and(|g| g.id.trim().is_empty())
        {
            return Err(invalid());
        }
        previous = event.at_ns;
        at_ns.push(scaled_ns(event.at_ns - start, speed).ok_or_else(invalid)?);
        let key = (&event.graph, &event.source, &event.target, event.index);
        let count = counts.entry(key).or_insert(0_u64);
        *count = count.checked_add(1).ok_or_else(invalid)?;
    }
    let counts = counts
        .into_iter()
        .map(|((graph, source, target, index), count)| EdgeCount {
            graph: graph.clone(),
            source: source.clone(),
            target: target.clone(),
            index,
            count,
        })
        .collect();
    Ok(Replay {
        run_id: trace.run_id.clone(),
        incomplete: trace.incomplete,
        counts,
        at_ns,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TransferTrace {
        let event = Transfer {
            at_ns: u64::MAX - 3,
            graph: None,
            source: "測定".into(),
            target: "表示".into(),
            index: 0,
            frame: 0,
        };
        TransferTrace {
            run_id: "実行1".into(),
            incomplete: true,
            events: vec![
                event.clone(),
                Transfer {
                    frame: 1,
                    at_ns: u64::MAX - 2,
                    ..event.clone()
                },
                Transfer {
                    index: 1,
                    at_ns: u64::MAX,
                    ..event
                },
            ],
        }
    }

    #[test]
    fn counts_ignore_frames_and_speed_but_distinguish_versions_and_slots() {
        let mut trace = sample();
        for version in [2, 1] {
            trace.events.push(Transfer {
                graph: Some(GraphRef {
                    id: "処理".into(),
                    version,
                }),
                ..trace.events[2].clone()
            });
        }
        let normal = replay(&trace, 1.0).unwrap();
        let slow = replay(&trace, 0.5).unwrap();
        assert_eq!(normal.at_ns, [0, 1, 3, 3, 3]);
        assert_eq!(slow.at_ns, [0, 2, 6, 6, 6]);
        assert_eq!(normal.counts, slow.counts);
        assert!(slow.incomplete);
        assert_eq!(slow.counts.len(), 4);
        assert_eq!(slow.counts[0].count, 2);
        assert_eq!(slow.counts[1].count, 1);
        assert_eq!(slow.counts[2].graph.as_ref().unwrap().version, 1);
    }

    #[test]
    fn preserves_nanoseconds_and_rejects_overflow() {
        assert_eq!(scaled_ns(u64::MAX, 1.0), Some(u64::MAX));
        assert_eq!(scaled_ns(u64::MAX, 2.0), Some(u64::MAX / 2));
        assert_eq!(scaled_ns(u64::MAX, 0.5), None);
        assert_eq!(scaled_ns(5, 1.5), Some(3));
        assert_eq!(scaled_ns(1, f64::from_bits(1)), None);
        assert_eq!(scaled_ns(1, f64::MIN_POSITIVE), None);
        assert_eq!(scaled_ns(u64::MAX, f64::MAX), Some(0));
        let mut trace = sample();
        trace.events[0].at_ns = 0;
        assert!(replay(&trace, 0.5).is_err());
    }

    #[test]
    fn invalid_metadata_speed_and_backwards_time() {
        for speed in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert!(replay(&sample(), speed).is_err());
        }
        let mut trace = sample();
        trace.events.swap(1, 2);
        assert!(replay(&trace, 1.0).is_err());
        trace.events.truncate(1);
        trace.events[0].target.clear();
        assert!(replay(&trace, 1.0).is_err());
        trace.events.clear();
        assert!(replay(&trace, 1.0).unwrap().counts.is_empty());
        trace.run_id = "  ".into();
        assert!(replay(&trace, 1.0).is_err());
    }
}
