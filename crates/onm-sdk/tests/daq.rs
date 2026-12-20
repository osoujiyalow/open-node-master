use onm_sdk::daq::*;
use onm_sdk::instrument::Instrument;
use std::io::{Read, Write};
fn plan(id: &str) -> Plan {
    let path = format!(
        "{}/../../examples/daq/{id}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
fn run(p: Plan) -> Record {
    Task::new(p).unwrap().run().unwrap()
}
#[test]
fn deadline_includes_trigger_and_does_not_pad() {
    let mut p = plan("timeout");
    let r = run(p.clone());
    assert_eq!(r.elapsed_ms, 100);
    assert_eq!(r.status, "timeout");
    assert_eq!(r.rows, [vec![1.], vec![2.]]);
    assert_eq!(
        r.history,
        [
            State::Ready,
            State::Armed,
            State::Running,
            State::Stopped,
            State::Released
        ]
    );
    p.deadline_ms = 120;
    let r = run(p.clone());
    assert_eq!(r.status, "complete");
    assert_eq!(r.rows.len(), 4);
    p.events[0].edge = Edge::Falling;
    let r = run(p);
    assert!(r.rows.is_empty());
    assert_eq!(r.ignored, 1);
}
#[test]
fn retrigger_and_order() {
    let r = run(plan("digital"));
    assert_eq!(r.starts_ms, [5, 25]);
    assert_eq!(r.ignored, 1);
    assert_eq!(r.rows[1], [0., 1., 0.]);
    assert_eq!(r.rows[17], r.rows[1]);
    assert_eq!(r.elapsed_ms, 41);
}
#[test]
fn continuous_is_never_complete() {
    let mut p = plan("continuous");
    let r = run(p.clone());
    assert_eq!(r.status, "window_end");
    assert_eq!(r.rows.len(), 100);
    p.deadline_ms = 101;
    let r = run(p);
    assert_eq!(r.status, "overflow");
    assert_eq!(r.rows.len(), 100);
    assert_eq!(r.elapsed_ms, 101);
}
#[test]
fn reusable_until_release() {
    let mut task = Task::new(plan("analog")).unwrap();
    assert_eq!(task.record().state, State::Ready);
    assert!(task.wait().is_err());
    for _ in 0..2 {
        task.start().unwrap();
        assert!(task.start().is_err());
        assert_eq!(task.wait().unwrap(), "complete");
        assert!(task.wait().is_err());
        assert_eq!(task.record().rows[8], [5., -2.]);
        task.stop().unwrap();
    }
    task.release().unwrap();
    assert!(task.release().is_err());
    assert!(task.start().is_err());
}
#[test]
fn validate_whole_output_before_start() {
    let mut p = plan("timeout");
    for v in [f64::NAN, 11., f64::INFINITY] {
        p.values[3][0] = v;
        assert!(Task::new(p.clone()).is_err());
    }
    let mut p = plan("digital_out");
    assert_eq!(run(p.clone()).rows, p.values);
    p.values[3].pop();
    assert!(p.validate().is_err());
    p.values[3].push(2.);
    assert!(p.validate().is_err());
}
#[test]
fn reject_invalid_routes_clocks_and_capacity() {
    let mut p = plan("analog");
    for ch in ["ai0", "di0", "ai7", "実機"] {
        p.channels[1] = ch.into();
        assert!(p.validate().is_err());
    }
    let mut p = plan("analog");
    p.device = "hardware".into();
    assert!(p.validate().is_err());
    let mut p = plan("analog");
    p.hz = 0;
    assert!(p.validate().is_err());
    let mut p = plan("analog");
    p.capacity = 0;
    assert!(p.validate().is_err());
    let mut p = plan("analog");
    p.samples = usize::MAX;
    assert!(p.validate().is_err());
}
#[test]
fn pulse_and_edge_counts() {
    let mut p = plan("pulse");
    let r = run(p.clone());
    assert_eq!(r.rows.iter().filter(|x| x[0] == 1.).count(), 24);
    p.pulse.as_mut().unwrap().high = 8;
    assert!(p.validate().is_err());
    let mut p = plan("counter");
    assert_eq!(run(p.clone()).rows[3], [2.]);
    p.count_edge = Some(Edge::Falling);
    assert_eq!(run(p).rows[3], [1.]);
}
#[test]
fn serial_framing_and_permission() {
    #[derive(Default)]
    struct Port {
        sent: Vec<u8>,
        reply: std::io::Cursor<Vec<u8>>,
    }
    impl Write for Port {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.sent.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Read for Port {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.reply.read(b)
        }
    }
    let mut port = Port::default();
    port.reply
        .get_mut()
        .extend_from_slice("温度\r\n".as_bytes());
    let mut s = Instrument::new(&mut port);
    assert!(s.query("READ?", false).is_err());
    assert!(s.query("A\nB", true).is_err());
    assert_eq!(s.query("READ?", true).unwrap(), "温度");
    assert_eq!(port.sent, b"READ?\n");
    for bad in [vec![0xff, 10], vec![b'x'; 4097], b"partial".to_vec()] {
        let mut port = Port {
            reply: std::io::Cursor::new(bad),
            ..Default::default()
        };
        assert!(Instrument::new(&mut port).query("READ?", true).is_err());
    }
}
#[test]
fn tcp_local_loopback() {
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut server, _) = listener.accept().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    server
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let t = std::thread::spawn(move || {
        let mut b = [0; 6];
        server.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"*IDN?\n");
        server.write_all(b"mock0\n").unwrap();
    });
    assert_eq!(
        Instrument::new(client).query("*IDN?", true).unwrap(),
        "mock0"
    );
    t.join().unwrap();
}

#[test]
fn on_demand_backend_needs_separate_grant() {
    use onm_sdk::device::*;
    use std::time::{Duration, Instant};
    let mut value = 0.;
    let mut v = Point::<MockSdk>::Virtual(&mut value);
    v.write(4.).unwrap();
    assert!(v.write(11.).is_err());
    assert_eq!(v.read().unwrap(), 4.);
    let sdk = MockSdk::new("bench");
    let id = sdk.reference().clone();
    let mut device = DeviceAdapter::new(id.clone(), sdk);
    assert!(
        Point::Adapter {
            device: &mut device,
            principal: "demo",
            grant: None
        }
        .read()
        .is_err()
    );
    let g = DeviceGrant {
        sdk: id,
        principal: "demo".into(),
        device: "bench".into(),
        action: DeviceAction::Read,
        expires_at: Instant::now() + Duration::from_secs(3),
    };
    let mut p = Point::Adapter {
        device: &mut device,
        principal: "demo",
        grant: Some(&g),
    };
    assert_eq!(p.read().unwrap(), 3.);
    assert!(p.write(2.).is_err());
}
