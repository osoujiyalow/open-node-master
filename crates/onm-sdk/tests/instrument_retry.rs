use onm_sdk::instrument::Instrument;
use std::{
    collections::VecDeque,
    io::{ErrorKind, Read, Result, Write},
};

#[derive(Default)]
struct Port {
    replies: VecDeque<std::result::Result<Vec<u8>, ErrorKind>>,
    reads: usize,
    sent: Vec<u8>,
    fail_flush: bool,
}
impl Write for Port {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.sent.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> Result<()> {
        if self.fail_flush {
            Err(ErrorKind::TimedOut.into())
        } else {
            Ok(())
        }
    }
}
impl Read for Port {
    fn read(&mut self, dst: &mut [u8]) -> Result<usize> {
        self.reads += 1;
        let reply = self.replies.pop_front().expect("extra read")?;
        dst[..reply.len()].copy_from_slice(&reply);
        Ok(reply.len())
    }
}

#[test]
fn retry_preserves_split_utf8_and_never_resends_command() {
    let text = "測定完了\r\n".as_bytes();
    let mut port = Port {
        replies: [
            Ok(text[..1].to_vec()),
            Err(ErrorKind::TimedOut),
            Err(ErrorKind::WouldBlock),
            Ok(text[1..].to_vec()),
        ]
        .into(),
        ..Port::default()
    };
    assert_eq!(
        Instrument::new(&mut port)
            .query_with_read_retries("READ?", true, 2)
            .unwrap(),
        "測定完了"
    );
    assert_eq!(port.sent, b"READ?\n");
    assert_eq!(port.reads, 4);
}

#[test]
fn bounded_retry_or_terminal_failure_requires_reconnection() {
    for (failure, limit, reads, code) in [
        (ErrorKind::TimedOut, 2, 3, "READ_TIMEOUT"),
        (ErrorKind::TimedOut, 0, 1, "IO"),
        (ErrorKind::BrokenPipe, 2, 1, "IO"),
    ] {
        let mut port = Port {
            replies: vec![Err(failure); reads].into(),
            ..Port::default()
        };
        let mut link = Instrument::new(&mut port);
        assert_eq!(
            link.query_with_read_retries("READ?", true, limit)
                .unwrap_err()
                .code,
            code
        );
        assert_eq!(link.query("READ?", true).unwrap_err().node, "reconnect");
        assert_eq!(port.reads, reads);
        assert_eq!(port.sent, b"READ?\n");
    }
}

#[test]
fn uncertain_write_and_denial_are_never_retried() {
    let mut port = Port {
        fail_flush: true,
        ..Port::default()
    };
    let mut link = Instrument::new(&mut port);
    assert_eq!(
        link.query_with_read_retries("START", false, 2)
            .unwrap_err()
            .code,
        "DENIED"
    );
    assert_eq!(
        link.query_with_read_retries("START", true, 2)
            .unwrap_err()
            .code,
        "IO"
    );
    assert_eq!(port.sent, b"START\n");
    assert_eq!(port.reads, 0);
}

#[test]
fn retries_share_one_frame_budget() {
    let mut port = Port {
        replies: [
            Ok(vec![b'a'; 4095]),
            Err(ErrorKind::TimedOut),
            Ok(b"bb\n".to_vec()),
        ]
        .into(),
        ..Port::default()
    };
    let error = Instrument::new(&mut port)
        .query_with_read_retries("READ?", true, 2)
        .unwrap_err();
    assert_eq!(error.node, "frame");
    assert_eq!(port.sent, b"READ?\n");
}

#[test]
fn full_frame_without_newline_fails_before_another_read() {
    let mut port = Port {
        replies: [Ok(vec![b'x'; 4096])].into(),
        ..Port::default()
    };
    let error = Instrument::new(&mut port)
        .query_with_read_retries("READ?", true, 2)
        .unwrap_err();
    assert_eq!(error.node, "frame");
    assert_eq!(port.reads, 1);
    let mut frame = vec![b'x'; 4095];
    frame.push(b'\n');
    let mut port = Port {
        replies: [Ok(frame)].into(),
        ..Port::default()
    };
    assert_eq!(
        Instrument::new(&mut port)
            .query("READ?", true)
            .unwrap()
            .len(),
        4095
    );
}

#[test]
fn partial_write_stops_before_read_and_requires_reconnect() {
    #[derive(Default)]
    struct Partial(Vec<u8>, usize);
    impl Write for Partial {
        fn write(&mut self, b: &[u8]) -> Result<usize> {
            self.1 += 1;
            if self.1 == 1 {
                self.0.extend_from_slice(&b[..2]);
                return Ok(2);
            }
            Err(ErrorKind::TimedOut.into())
        }
        fn flush(&mut self) -> Result<()> {
            panic!("no flush after failed write")
        }
    }
    impl Read for Partial {
        fn read(&mut self, _: &mut [u8]) -> Result<usize> {
            panic!("no read after failed write")
        }
    }
    let mut port = Partial::default();
    let mut link = Instrument::new(&mut port);
    assert_eq!(
        link.query_with_read_retries("START", true, 2)
            .unwrap_err()
            .code,
        "IO"
    );
    assert_eq!(link.query("START", true).unwrap_err().node, "reconnect");
    assert_eq!(port.0, b"ST");
    assert_eq!(port.1, 2);
}
