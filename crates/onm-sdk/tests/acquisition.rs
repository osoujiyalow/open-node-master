use onm_core::{Diagnostic, Op, Project, Value};
use onm_sdk::{
    acquisition::{Batch, materialize},
    device::*,
};
use std::time::{Duration, Instant};
fn sample() -> Project {
    Project::read(include_bytes!("../../../examples/daq/synchronized.onm")).unwrap()
}
fn plan(p: &mut Project, index: usize) -> &mut serde_json::Value {
    let Op::Acquire { plan, .. } = &mut p.graph.nodes[index].op else {
        panic!()
    };
    plan
}
#[test]
fn shared_clock_and_snapshot() {
    let p = sample();
    let mut frames = [vec![], vec![]];
    let mut times = [vec![], vec![]];
    let q = materialize(&p, |f| {
        frames[f.task].push(f.ms);
        times[f.task].extend(f.times_ms);
        Ok(())
    })
    .unwrap();
    assert_eq!(frames[0], frames[1]);
    assert_eq!(frames[0].len(), 80);
    assert_eq!(times[0][1], times[1][0]);
    assert_eq!(times[1][199], 2000.);
    assert_eq!(
        onm_engine::run_project(&q, 1).unwrap().outputs["samples"],
        Value::Number(400.)
    );
    assert_eq!(p, sample());
    assert!(onm_engine::run_project(&p, 1).is_err());
    let saved = p.to_v2_bytes().unwrap();
    assert!(Batch::prepare(&Project::read(&saved).unwrap()).is_ok());
    let mut legacy = serde_json::to_value(p).unwrap();
    legacy["schema_version"] = 1.into();
    assert!(Project::read(&serde_json::to_vec(&legacy).unwrap()).is_err());
}
#[test]
fn shared_task_distributes_two_channels() {
    let mut p = sample();
    plan(&mut p, 0)["channels"] = serde_json::json!(["ai0", "ai1"]);
    p.graph.nodes[2].op = Op::Acquire {
        plan: plan(&mut p, 0).clone(),
        channel: 1,
    };
    let q = materialize(&p, |f| {
        assert_eq!(f.task, 0);
        Ok(())
    })
    .unwrap();
    let out = onm_engine::run_project(&q, 1).unwrap().outputs;
    assert_ne!(out["wave0"], out["wave1"]);
}
#[test]
fn reject_conflict_before_start() {
    for (key, v) in [
        ("channels", serde_json::json!(["ai0"])),
        ("name", serde_json::json!("電圧")),
        ("device", serde_json::json!("other")),
    ] {
        let mut p = sample();
        plan(&mut p, 2)[key] = v;
        assert!(materialize(&p, |_| panic!("started")).is_err());
    }
}
#[test]
fn no_publication_after_failed_write_or_timeout() {
    let mut p = sample();
    assert_eq!(
        materialize(&p, |_| Err(Diagnostic::new("IO", "sink")))
            .unwrap_err()
            .code,
        "IO"
    );
    plan(&mut p, 0)["deadline_ms"] = 51.into();
    let mut rows = 0;
    let failure = materialize(&p, |f| {
        if f.task == 0 {
            rows += f.rows.len()
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(failure.code, "TIMEOUT");
    assert_eq!(rows, 10);
}
#[test]
fn trigger_gaps_are_preserved() {
    let mut p = sample();
    *plan(&mut p, 2) =
        serde_json::from_slice(include_bytes!("../../../examples/daq/digital.json")).unwrap();
    let mut times = vec![];
    materialize(&p, |f| {
        if f.task == 1 {
            times.extend(f.times_ms)
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(times.len(), 32);
    assert_eq!(times[15], 21.);
    assert_eq!(times[16], 26.);
}
struct Driver {
    sdk: MockSdk,
    counts: std::rc::Rc<std::cell::RefCell<Vec<usize>>>,
}
impl DeviceSdk for Driver {
    fn reference(&self) -> &SdkRef {
        self.sdk.reference()
    }
    fn capabilities(&self) -> Capabilities {
        self.sdk.capabilities()
    }
    fn device_id(&self) -> &str {
        self.sdk.device_id()
    }
    fn read(&mut self) -> Result<f64, Diagnostic> {
        unreachable!()
    }
    fn write(&mut self, _: f64) -> Result<(), Diagnostic> {
        unreachable!()
    }
}
impl InputStream for Driver {
    fn begin_input(&mut self, _: Instant) -> Result<(), Diagnostic> {
        self.counts.borrow_mut().push(0);
        Ok(())
    }
    fn next_input(&mut self, max: usize, _: Instant) -> Result<Vec<f64>, Diagnostic> {
        self.counts.borrow_mut().push(max);
        Ok(vec![1.; max])
    }
    fn end_input(&mut self) -> Result<(), Diagnostic> {
        self.counts.borrow_mut().push(999);
        Ok(())
    }
}
#[test]
fn bounded_driver_checks_and_cleanup() {
    let counts = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let d = Driver {
        sdk: MockSdk::new("meter"),
        counts: counts.clone(),
    };
    let sdk = d.reference().clone();
    let mut a = DeviceAdapter::new(sdk.clone(), d);
    let g = DeviceGrant {
        sdk,
        device: "meter".into(),
        principal: "lab".into(),
        action: DeviceAction::Read,
        expires_at: Instant::now() + Duration::from_secs(5),
    };
    assert!(a.capture("other", &g, 300, |_| Ok(())).is_err());
    assert!(counts.borrow().is_empty());
    a.capture("lab", &g, 300, |_| Ok(())).unwrap();
    assert_eq!(*counts.borrow(), vec![0, 256, 44, 999]);
    counts.borrow_mut().clear();
    assert!(
        a.capture("lab", &g, 300, |_| Err(Diagnostic::new("IO", "sink")))
            .is_err()
    );
    assert_eq!(*counts.borrow(), vec![0, 256, 999]);
}

#[test]
fn shared_deadline_flushes_all_tasks_through_51_ms_in_either_order() {
    for reversed in [false, true] {
        let mut p = sample();
        plan(&mut p, 2)["deadline_ms"] = 51.into();
        if reversed {
            p.graph.nodes.swap(0, 2);
        }
        let mut times = [vec![], vec![]];
        let mut frames = [vec![], vec![]];
        let error = materialize(&p, |f| {
            let k = usize::from(f.channels[0] == "di0");
            assert_eq!(f.offset, times[k].len());
            assert_eq!(f.rows.len(), f.times_ms.len());
            times[k].extend(f.times_ms);
            frames[k].push(f.ms);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error, Diagnostic::new("TIMEOUT", "信号"));
        assert_eq!(
            times[0],
            (1..=10).map(|i| f64::from(i * 5)).collect::<Vec<_>>()
        );
        assert_eq!(times[1], [10., 20., 30., 40., 50.]);
        assert_eq!(frames, [vec![25, 50, 51], vec![25, 50, 51]]);
    }
}

#[test]
fn overflow_precedes_a_later_timeout_within_one_frame() {
    for reversed in [false, true] {
        let mut p = sample();
        plan(&mut p, 0)["deadline_ms"] = 72.into();
        plan(&mut p, 2)["capacity"] = 5.into();
        if reversed {
            p.graph.nodes.swap(0, 2);
        }
        let mut times = [vec![], vec![]];
        let error = materialize(&p, |f| {
            assert!(f.ms <= 60);
            times[usize::from(f.channels[0] == "di0")].extend(f.times_ms);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error, Diagnostic::new("LIMIT", "信号"));
        assert_eq!(times[0].len(), 12);
        assert_eq!(times[0].last(), Some(&60.));
        assert_eq!(times[1], [10., 20., 30., 40., 50.]);
    }
}

#[test]
fn completed_task_is_not_emitted_twice_and_ties_are_stable() {
    let mut p = sample();
    plan(&mut p, 0)["samples"] = 3.into();
    let mut ends = vec![];
    materialize(&p, |f| {
        if f.task == 0 {
            ends.push(f.ms);
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(ends, [15]);
    let mut p = sample();
    plan(&mut p, 0)["deadline_ms"] = 51.into();
    plan(&mut p, 2)["deadline_ms"] = 51.into();
    for _ in 0..2 {
        let error = materialize(&p, |_| Ok(())).unwrap_err();
        assert_eq!(error, Diagnostic::new("TIMEOUT", "信号"));
        p.graph.nodes.swap(0, 2);
    }
}
