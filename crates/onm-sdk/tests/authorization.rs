//! Scenarios 9–10. No transport, operating-system clock or hardware is involved.
use onm_core::Diagnostic;
use onm_sdk::authorization::{
    Action, Adapter, ConnectGrant, DeviceGrant, Grants, Request, RunGrant, dispatch,
    dispatch_checked,
};

const NOW: u64 = 90;
const DEADLINE: u64 = 100;
const ENDPOINT: &str = "mock:測定器";

#[derive(Default)]
struct Probe {
    calls: Vec<&'static str>,
    fail_at: Option<&'static str>,
    sent: Vec<(String, Action, Option<String>)>,
}

impl Probe {
    fn record(&mut self, phase: &'static str) -> Result<(), Diagnostic> {
        self.calls.push(phase);
        if self.fail_at == Some(phase) {
            Err(Diagnostic::new("IO", phase))
        } else {
            Ok(())
        }
    }
}

impl Adapter for Probe {
    fn connect(&mut self, _: Request<'_>) -> Result<(), Diagnostic> {
        self.record("connect")
    }

    fn send(&mut self, request: Request<'_>) -> Result<(), Diagnostic> {
        self.sent.push((
            request.device.to_owned(),
            request.action,
            request.endpoint.map(str::to_owned),
        ));
        self.record("send")
    }

    fn stop_local(&mut self) {
        self.calls.push("stop");
    }
}

fn fixture(action: Action) -> (Request<'static>, Grants<'static>) {
    let request = Request {
        principal: "実験者A",
        graph: "測定",
        revision: 3,
        isolated: true,
        device: "機器A",
        action,
        endpoint: None,
    };
    let grants = Grants {
        run: Some(RunGrant {
            principal: request.principal,
            graph: request.graph,
            revision: request.revision,
            expires_at: DEADLINE,
        }),
        device: Some(DeviceGrant {
            principal: request.principal,
            device: request.device,
            action,
            expires_at: DEADLINE,
        }),
        connect: None,
    };
    (request, grants)
}

fn rejected(request: Request<'_>, grants: Grants<'_>, code: &str) {
    let mut adapter = Probe::default();
    let error = dispatch(request, grants, || NOW, &mut adapter).unwrap_err();
    assert_eq!(error.code, code);
    assert!(adapter.calls.is_empty(), "{:?}", adapter.calls);
}

#[test]
fn output_requires_an_explicit_write_grant_on_every_dispatch() {
    let (output, mut grants) = fixture(Action::Output);
    let (_, read_only) = fixture(Action::CameraAcquire);
    rejected(output, Grants::default(), "DENIED");
    rejected(
        output,
        Grants {
            device: None,
            ..grants
        },
        "DENIED",
    );
    rejected(output, read_only, "DENIED");
    let mut adapter = Probe::default();
    dispatch(output, grants, || NOW, &mut adapter).unwrap();
    grants.device = None;
    let err = dispatch(output, grants, || NOW, &mut adapter).unwrap_err();
    assert_eq!(err.code, "DENIED");
    assert_eq!(adapter.calls, ["connect", "send"]);
}

#[test]
fn camera_instrument_and_daq_require_both_grants_before_connecting() {
    for action in [
        Action::CameraAcquire,
        Action::InstrumentQuery,
        Action::AcquisitionStart,
    ] {
        let (request, grants) = fixture(action);
        for (run, device) in [(false, false), (true, false), (false, true), (true, true)] {
            let permissions = Grants {
                run: grants.run.filter(|_| run),
                device: grants.device.filter(|_| device),
                connect: None,
            };
            if run && device {
                let mut adapter = Probe::default();
                dispatch(request, permissions, || NOW, &mut adapter).unwrap();
                assert_eq!(adapter.calls, ["connect", "send"]);
                assert_eq!(adapter.sent, [("機器A".into(), action, None)]);
            } else {
                rejected(request, permissions, "DENIED");
            }
        }
    }
}

#[test]
fn identity_revision_isolation_target_and_action_are_independently_bound() {
    let (request, grants) = fixture(Action::AcquisitionStart);
    for other in [
        Request {
            principal: "実験者B",
            ..request
        },
        Request {
            graph: "別の測定",
            ..request
        },
        Request {
            revision: 4,
            ..request
        },
        Request {
            isolated: false,
            ..request
        },
        Request {
            device: "機器B",
            ..request
        },
        Request {
            action: Action::Output,
            ..request
        },
    ] {
        rejected(other, grants, "DENIED");
    }
    let mut other = grants;
    other.run.as_mut().unwrap().principal = "実験者B";
    rejected(request, other, "DENIED");
    let mut other = grants;
    other.device.as_mut().unwrap().principal = "実験者B";
    rejected(request, other, "DENIED");
    let mut other = grants;
    other.device.as_mut().unwrap().device = " ";
    rejected(
        Request {
            device: " ",
            ..request
        },
        other,
        "DENIED",
    );
}

#[test]
fn external_endpoint_requires_an_independent_unexpired_connection_grant() {
    let (mut request, mut grants) = fixture(Action::InstrumentQuery);
    request.endpoint = Some(ENDPOINT);
    rejected(request, grants, "DENIED");
    let permit = ConnectGrant {
        principal: request.principal,
        endpoint: ENDPOINT,
        expires_at: DEADLINE,
    };
    for other in [
        ConnectGrant {
            principal: "実験者B",
            ..permit
        },
        ConnectGrant {
            endpoint: "mock:別機器",
            ..permit
        },
    ] {
        grants.connect = Some(other);
        rejected(request, grants, "DENIED");
    }
    grants.connect = Some(ConnectGrant {
        expires_at: NOW,
        ..permit
    });
    rejected(request, grants, "EXPIRED");
    grants.connect = Some(permit);
    rejected(
        request,
        Grants {
            run: None,
            ..grants
        },
        "DENIED",
    );
    rejected(
        request,
        Grants {
            device: None,
            ..grants
        },
        "DENIED",
    );
    let mut adapter = Probe::default();
    dispatch(request, grants, || DEADLINE - 1, &mut adapter).unwrap();
    assert_eq!(adapter.calls, ["connect", "send"]);
}

#[test]
fn an_expired_grant_blocks_start_or_stops_active_work_once() {
    let (request, grants) = fixture(Action::AcquisitionStart);
    for run_expires_first in [false, true] {
        let mut permissions = grants;
        if run_expires_first {
            permissions.device.as_mut().unwrap().expires_at += 10;
        } else {
            permissions.run.as_mut().unwrap().expires_at += 10;
        }
        let mut expired = permissions;
        if run_expires_first {
            expired.run.as_mut().unwrap().expires_at = NOW;
        } else {
            expired.device.as_mut().unwrap().expires_at = NOW;
        }
        rejected(request, expired, "EXPIRED");
        for (ticks, expected) in [
            ([NOW, DEADLINE, DEADLINE], &["connect", "stop"][..]),
            ([NOW, NOW, DEADLINE], &["connect", "send", "stop"][..]),
        ] {
            let mut clock = ticks.into_iter();
            let mut adapter = Probe::default();
            let err =
                dispatch(request, permissions, || clock.next().unwrap(), &mut adapter).unwrap_err();
            assert_eq!(err.code, "EXPIRED");
            assert_eq!(adapter.calls, expected);
        }
    }
}

#[test]
fn a_disconnect_or_reversed_clock_stops_locally_without_retry() {
    let (request, grants) = fixture(Action::InstrumentQuery);
    for (phase, expected) in [
        ("connect", &["connect", "stop"][..]),
        ("send", &["connect", "send", "stop"][..]),
    ] {
        let mut adapter = Probe {
            fail_at: Some(phase),
            ..Probe::default()
        };
        let err = dispatch(request, grants, || NOW, &mut adapter).unwrap_err();
        assert_eq!(err, Diagnostic::new("IO", phase));
        assert_eq!(adapter.calls, expected);
    }
    let mut clock = [NOW, NOW - 1].into_iter();
    let mut adapter = Probe::default();
    let err = dispatch(request, grants, || clock.next().unwrap(), &mut adapter).unwrap_err();
    assert_eq!(err.code, "TIME_RANGE");
    assert_eq!(adapter.calls, ["connect", "stop"]);
}

#[test]
fn revocation_is_checked_before_connect_send_and_success() {
    let (request, grants) = fixture(Action::Output);
    for (remaining, expected) in [
        (0, &[][..]),
        (1, &["connect", "stop"][..]),
        (2, &["connect", "send", "stop"][..]),
    ] {
        let mut adapter = Probe::default();
        let mut active = std::iter::repeat_n(true, remaining);
        let error = dispatch_checked(
            request,
            grants,
            || NOW,
            || active.next().unwrap_or(false),
            &mut adapter,
        )
        .unwrap_err();
        assert_eq!(error.code, "DENIED");
        assert_eq!(adapter.calls, expected);
    }
}

#[test]
fn unwinding_after_connection_stops_once() {
    let (request, grants) = fixture(Action::InstrumentQuery);
    let mut adapter = Probe::default();
    let mut clock = [NOW].into_iter();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        dispatch(
            request,
            grants,
            || clock.next().expect("clock unavailable"),
            &mut adapter,
        )
    }));
    assert!(result.is_err());
    assert_eq!(adapter.calls, ["connect", "stop"]);
}
