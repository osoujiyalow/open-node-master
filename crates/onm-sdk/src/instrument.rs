//! Host-supplied serial port or TCP stream with bounded UTF-8 line framing.
//! The trusted host sets I/O deadlines before handing over a stream.
use onm_core::{
    Diagnostic,
    recovery::{Operation, retry},
};
use std::io::{BufRead, BufReader, Read, Write};
pub struct Instrument<T> {
    port: BufReader<T>,
    faulted: bool,
}
impl<T: Read + Write> Instrument<T> {
    pub fn new(stream: T) -> Self {
        Self {
            port: BufReader::new(stream),
            faulted: false,
        }
    }
    pub fn query(&mut self, command: &str, allow: bool) -> Result<String, Diagnostic> {
        self.query_with_read_retries(command, allow, 0)
    }

    /// Write exactly one command. Only a timeout or WouldBlock while
    /// awaiting the response may resume the same bounded frame. Each read
    /// still needs a deadline configured by the host.
    pub fn query_with_read_retries(
        &mut self,
        command: &str,
        allow: bool,
        limit: u32,
    ) -> Result<String, Diagnostic> {
        if !allow {
            return Err(Diagnostic::new("DENIED", "instrument"));
        }
        if command.is_empty() || command.len() > 1024 || command.chars().any(char::is_control) {
            return Err(Diagnostic::new("ARGUMENT", "command"));
        }
        // Following a partial frame, reconnect before accepting another reply.
        if self.faulted {
            return Err(Diagnostic::new("IO", "reconnect"));
        }
        self.faulted = true;
        let error = |_: std::io::Error| Diagnostic::new("IO", "instrument");
        let stream = self.port.get_mut();
        stream
            .write_all(format!("{command}\n").as_bytes())
            .map_err(error)?;
        stream.flush().map_err(error)?;
        let mut bytes = Vec::new();
        retry(
            Operation::Read,
            limit,
            || {
                self.port
                    .by_ref()
                    .take(4096 - bytes.len() as u64)
                    .read_until(b'\n', &mut bytes)
                    .map_err(|e| match e.kind() {
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => {
                            Diagnostic::new("READ_TIMEOUT", "instrument")
                        }
                        _ => error(e),
                    })
            },
            |e| e.code == "READ_TIMEOUT",
        )
        .result
        .map_err(|e| {
            // Preserve the existing zero-retry query diagnostic.
            if limit == 0 && e.code == "READ_TIMEOUT" {
                Diagnostic::new("IO", "instrument")
            } else {
                e
            }
        })?;
        if bytes.len() > 4096 || bytes.pop() != Some(b'\n') {
            return Err(Diagnostic::new("IO", "frame"));
        }
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
        let reply = String::from_utf8(bytes).map_err(|_| Diagnostic::new("UTF8", "frame"))?;
        self.faulted = false;
        Ok(reply)
    }
}
