//! DBG-011. The parent, asynchronous origin and start order are independent.
#![forbid(unsafe_code)]

use onm_core::{
    GraphRef,
    call_history::{
        CallEvent::{self, End, Start},
        CallLink, CallRecord,
        CallStatus::{Cancelled, Failed, Succeeded},
        call_history,
    },
};

fn start(id: u64, parent: Option<u64>, origin: Option<u64>) -> CallEvent {
    Start {
        id,
        graph: Some(GraphRef {
            id: "計測".into(),
            version: 2,
        }),
        parent,
        origin,
    }
}

fn root() -> CallEvent {
    Start {
        id: 0,
        graph: None,
        parent: None,
        origin: None,
    }
}

#[test]
fn recursive_siblings_keep_start_order_and_exact_parent_when_last_child_finishes_first() {
    let rows: Vec<CallRecord> = call_history(vec![
        root(),
        start(90, Some(0), None),
        start(44, Some(90), None),
        start(3, Some(90), None),
        End {
            id: 3,
            status: Succeeded,
        },
        End {
            id: 44,
            status: Failed,
        },
        End {
            id: 90,
            status: Cancelled,
        },
        End {
            id: 0,
            status: Failed,
        },
    ])
    .unwrap();
    assert_eq!(
        rows.iter().map(|r| r.id).collect::<Vec<_>>(),
        [0, 90, 44, 3]
    );
    assert!(rows[0].graph.is_none());
    assert_eq!(rows[0].parent, CallLink::None);
    assert_eq!(rows[1].parent, CallLink::Known(0));
    for row in &rows[2..] {
        assert_eq!(row.parent, CallLink::Known(90));
        assert_eq!(row.origin, CallLink::None);
        assert_eq!(row.graph, rows[1].graph);
        let graph = row.graph.as_ref().unwrap();
        assert_eq!(graph.id, "計測");
        assert_eq!(graph.version, 2);
    }
    assert_eq!(rows[1].status, Some(Cancelled));
    assert_eq!(rows[2].status, Some(Failed));
    assert_eq!(rows[3].status, Some(Succeeded));
}

#[test]
fn asynchronous_origin_survives_exit_without_becoming_the_parent() {
    let rows = call_history(vec![
        root(),
        start(2, Some(0), None),
        start(9, Some(0), Some(2)),
        End {
            id: 2,
            status: Succeeded,
        },
        start(11, None, Some(2)),
        End {
            id: 9,
            status: Cancelled,
        },
    ])
    .unwrap();
    assert_eq!(rows[2].origin, CallLink::Known(2));
    assert_eq!(rows[2].parent, CallLink::Known(0));
    assert_eq!(rows[2].status, Some(Cancelled));
    assert_eq!(rows[3].origin, CallLink::Known(2));
    assert_eq!(rows[3].parent, CallLink::None);
    assert_eq!(rows[3].status, None);
    assert_eq!(rows[0].status, None);
}

#[test]
fn missing_links_are_not_backfilled_by_later_starts_or_nearby_records() {
    let rows = call_history(vec![
        root(),
        start(1, Some(u64::MAX), Some(0)),
        start(2, Some(0), Some(7)),
        start(3, Some(8), Some(9)),
        start(u64::MAX, None, None),
        start(7, None, None),
    ])
    .unwrap();
    assert_eq!(rows[1].parent, CallLink::Missing(u64::MAX));
    assert_eq!(rows[1].origin, CallLink::Known(0));
    assert_eq!(rows[2].parent, CallLink::Known(0));
    assert_eq!(rows[2].origin, CallLink::Missing(7));
    assert_eq!(rows[3].parent, CallLink::Missing(8));
    assert_eq!(rows[3].origin, CallLink::Missing(9));
    assert_eq!(rows[4].id, u64::MAX);
    assert_eq!(rows[5].parent, CallLink::None);
    assert_eq!(rows[5].origin, CallLink::None);
}

#[test]
fn empty_history_is_valid_but_duplicate_or_unpaired_events_are_rejected() {
    assert!(call_history(vec![]).unwrap().is_empty());
    for events in [
        vec![root(), root()],
        vec![
            root(),
            End {
                id: 0,
                status: Succeeded,
            },
            root(),
        ],
        vec![
            root(),
            End {
                id: 0,
                status: Failed,
            },
            End {
                id: 0,
                status: Cancelled,
            },
        ],
        vec![End {
            id: 0,
            status: Succeeded,
        }],
        vec![
            root(),
            End {
                id: 12,
                status: Succeeded,
            },
        ],
    ] {
        assert!(call_history(events).is_err());
    }
}
