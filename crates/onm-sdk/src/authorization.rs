//! ONM-019/020. Host-side authorization for one synchronous mock operation.
//! Only the trusted host supplies identity, the pinned graph revision, actual
//! isolation status, target, grants and monotonic clock. Never deserialize these
//! from a graph or accept them as client assertions. No I/O is implemented here.
use onm_core::Diagnostic;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    CameraAcquire,
    InstrumentQuery,
    AcquisitionStart,
    Output,
}

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub principal: &'a str,
    pub graph: &'a str,
    pub revision: u64,
    pub isolated: bool,
    pub device: &'a str,
    pub action: Action,
    /// None identifies a local operation. An adapter must never infer an
    /// external endpoint or redirect a request to another device.
    pub endpoint: Option<&'a str>,
}

#[derive(Clone, Copy, Debug)]
pub struct RunGrant<'a> {
    pub principal: &'a str,
    pub graph: &'a str,
    pub revision: u64,
    pub expires_at: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct DeviceGrant<'a> {
    pub principal: &'a str,
    pub device: &'a str,
    pub action: Action,
    pub expires_at: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct ConnectGrant<'a> {
    pub principal: &'a str,
    pub endpoint: &'a str,
    pub expires_at: u64,
}

/// Exclusive deadlines expressed in the same ticks as the host clock.
/// The empty set grants no privileges.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grants<'a> {
    pub run: Option<RunGrant<'a>>,
    pub device: Option<DeviceGrant<'a>>,
    pub connect: Option<ConnectGrant<'a>>,
}

impl Grants<'_> {
    // Immutable request and grants allow resolving the scope once. No adapter
    // method, even a metadata query, is needed to determine the deadline.
    fn deadline(self, request: Request<'_>) -> Result<u64, Diagnostic> {
        let denied = || Diagnostic::new("DENIED", "authorization");
        let run = self.run.ok_or_else(denied)?;
        let device = self.device.ok_or_else(denied)?;
        if !request.isolated
            || request.principal.trim().is_empty()
            || request.graph.trim().is_empty()
            || request.device.trim().is_empty()
            || request.principal != run.principal
            || request.graph != run.graph
            || request.revision != run.revision
            || request.principal != device.principal
            || request.device != device.device
            || request.action != device.action
        {
            return Err(denied());
        }
        let mut deadline = run.expires_at.min(device.expires_at);
        if let Some(endpoint) = request.endpoint {
            let connect = self.connect.ok_or_else(denied)?;
            if endpoint.trim().is_empty()
                || request.principal != connect.principal
                || endpoint != connect.endpoint
            {
                return Err(denied());
            }
            deadline = deadline.min(connect.expires_at);
        }
        Ok(deadline)
    }
}

/// Trusted synchronous mock. Both steps must be bounded and must return an
/// error on simulated disconnect. No work may outlive a successful send.
pub trait Adapter {
    fn connect(&mut self, request: Request<'_>) -> Result<(), Diagnostic>;
    fn send(&mut self, request: Request<'_>) -> Result<(), Diagnostic>;
    /// Must work after partial initialization, independently of the grants,
    /// remote connection or AI client.
    fn stop_local(&mut self);
}

/// Check before connecting, immediately before sending, and before reporting
/// success. After any attempted connection, failure invokes one local stop.
/// A late failure cannot undo a send, so dispatch never retries either step.
pub fn dispatch(
    request: Request<'_>,
    grants: Grants<'_>,
    now: impl FnMut() -> u64,
    adapter: &mut impl Adapter,
) -> Result<(), Diagnostic> {
    dispatch_checked(request, grants, now, || true, adapter)
}

/// For revocable grants, the host must check that the original authorizations
/// are still active at each boundary. Never renew by substituting new grants.
pub fn dispatch_checked(
    request: Request<'_>,
    grants: Grants<'_>,
    mut now: impl FnMut() -> u64,
    mut active: impl FnMut() -> bool,
    adapter: &mut impl Adapter,
) -> Result<(), Diagnostic> {
    let deadline = grants.deadline(request)?;
    let mut previous = 0;
    let mut check = || {
        if !active() {
            return Err(Diagnostic::new("DENIED", "authorization"));
        }
        let tick = now();
        if tick < previous {
            return Err(Diagnostic::new("TIME_RANGE", "authorization"));
        }
        if tick >= deadline {
            return Err(Diagnostic::new("EXPIRED", "authorization"));
        }
        previous = tick;
        Ok(())
    };

    check()?;
    struct StopOnFailure<'a, A: Adapter> {
        adapter: &'a mut A,
        completed: bool,
    }
    impl<A: Adapter> Drop for StopOnFailure<'_, A> {
        fn drop(&mut self) {
            if !self.completed {
                self.adapter.stop_local();
            }
        }
    }
    let mut guard = StopOnFailure {
        adapter,
        completed: false,
    };
    guard.adapter.connect(request)?;
    check()?;
    guard.adapter.send(request)?;
    check()?;
    guard.completed = true;
    Ok(())
}
