//! DBG-011. Resolve each relationship against the observed prefix of a trace.
//! Missing records never imply that the most recent call is a parent.
use crate::{Diagnostic, GraphRef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CallEvent {
    Start {
        id: u64,
        graph: Option<GraphRef>,
        parent: Option<u64>,
        origin: Option<u64>,
    },
    End {
        id: u64,
        status: CallStatus,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CallStatus {
    Succeeded,
    Failed,
    Cancelled,
}

/// None means no ID was recorded. Missing retains a referenced but unseen ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CallLink {
    None,
    Known(u64),
    Missing(u64),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallRecord {
    pub id: u64,
    pub graph: Option<GraphRef>,
    pub parent: CallLink,
    pub origin: CallLink,
    /// None for a call whose end was not observed.
    pub status: Option<CallStatus>,
}

/// Keep the start order even when siblings finish out of order. Resolve
/// synchronous parents and asynchronous origins separately, retaining ended
/// callers for subsequent links. A call ID identifies one invocation only.
pub fn call_history(events: Vec<CallEvent>) -> Result<Vec<CallRecord>, Diagnostic> {
    let mut rows: Vec<CallRecord> = Vec::new();
    let mut positions: BTreeMap<u64, usize> = BTreeMap::new();
    let invalid = |id: u64| Diagnostic::new("ARGUMENT", &format!("call_{id}"));
    for event in events {
        match event {
            CallEvent::Start {
                id,
                graph,
                parent,
                origin,
            } => {
                if positions.contains_key(&id) {
                    return Err(invalid(id));
                }
                let resolve = |link| match link {
                    None => CallLink::None,
                    Some(k) if positions.contains_key(&k) => CallLink::Known(k),
                    Some(k) => CallLink::Missing(k),
                };
                let row = CallRecord {
                    id,
                    graph,
                    parent: resolve(parent),
                    origin: resolve(origin),
                    status: None,
                };
                positions.insert(id, rows.len());
                rows.push(row);
            }
            CallEvent::End { id, status } => {
                let index = positions.get(&id).ok_or_else(|| invalid(id))?;
                let row = &mut rows[*index];
                if row.status.is_some() {
                    return Err(invalid(id));
                }
                row.status = Some(status);
            }
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_only_previously_seen_ids_even_for_closed_origins() {
        let input = r#"[
            {"start":{"id":42}},
            {"end":{"id":42,"status":"succeeded"}},
            {"start":{"id":6,"origin":42,"parent":7}},
            {"start":{"id":7,"parent":6,"origin":8}},
            {"start":{"id":8}}
        ]"#;
        let events: Vec<CallEvent> = serde_json::from_str(input).unwrap();
        let rows = call_history(events).unwrap();
        assert_eq!(rows[1].origin, CallLink::Known(42));
        assert_eq!(rows[1].parent, CallLink::Missing(7));
        assert_eq!(rows[2].parent, CallLink::Known(6));
        assert_eq!(rows[2].origin, CallLink::Missing(8));
        assert_eq!(rows[3].status, None);
        assert_eq!(rows[3].parent, CallLink::None);
        assert_eq!(rows[3].origin, CallLink::None);
    }

    #[test]
    fn event_roundtrip_preserves_ids_and_rejects_unknown_fields() {
        let event = CallEvent::Start {
            id: u64::MAX,
            graph: Some(GraphRef {
                id: "計測".into(),
                version: 3,
            }),
            parent: Some(0),
            origin: None,
        };
        let bytes = serde_json::to_vec(&event).unwrap();
        assert_eq!(serde_json::from_slice::<CallEvent>(&bytes).unwrap(), event);
        for invalid in [
            r#"{"start":{"id":1,"parent_id":7}}"#,
            r#"{"end":{"id":1,"status":"failed","extra":true}}"#,
            r#"{"end":{"id":1,"status":"unknown"}}"#,
        ] {
            assert!(serde_json::from_str::<CallEvent>(invalid).is_err());
        }
    }
}
