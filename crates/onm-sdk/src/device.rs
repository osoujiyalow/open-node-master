//! ONM-022: capability and permission checks for one device per SDK instance.
//! Trusted host code supplies grants. A graph cannot issue them. This boundary
//! covers synchronous operations only, with no FFI, transport or hardware driver.
use onm_core::Diagnostic;
use std::time::Instant;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SdkRef {
    pub id: String,
    pub version: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceAction {
    Read,
    Write,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Capabilities {
    pub read: bool,
    pub write: bool,
}

/// A host-issued permission for exactly one operation, SDK revision and device.
/// The deadline is exclusive and uses the process's monotonic clock.
#[derive(Debug)]
pub struct DeviceGrant {
    pub principal: String,
    pub sdk: SdkRef,
    pub device: String,
    pub action: DeviceAction,
    pub expires_at: Instant,
}

/// Implement on the trusted adapter side. Identity and capability queries must
/// be metadata-only and must never open the device. Do not expose a raw SDK
/// instance to graph code. An FFI wrapper would additionally need to verify
/// buffer lengths, ownership and lifetimes before every external call.
pub trait DeviceSdk {
    fn reference(&self) -> &SdkRef;
    fn device_id(&self) -> &str;
    fn capabilities(&self) -> Capabilities;
    fn read(&mut self) -> Result<f64, Diagnostic>;
    fn write(&mut self, value: f64) -> Result<(), Diagnostic>;
}

pub struct DeviceAdapter<S> {
    expected: SdkRef,
    sdk: S,
}

impl<S: DeviceSdk> DeviceAdapter<S> {
    /// Registration alone never authorizes a read or write.
    pub fn new(expected: SdkRef, sdk: S) -> Self {
        Self { expected, sdk }
    }

    fn authorize(
        &self,
        principal: &str,
        grant: Option<&DeviceGrant>,
        action: DeviceAction,
    ) -> Result<(), Diagnostic> {
        let device = self.sdk.device_id();
        let capabilities = self.sdk.capabilities();
        let supported = match action {
            DeviceAction::Read => capabilities.read,
            DeviceAction::Write => capabilities.write,
        };
        if !supported
            || self.sdk.reference() != &self.expected
            || self.expected.id.trim().is_empty()
        {
            return Err(Diagnostic::new("UNSUPPORTED", device));
        }
        let allowed = grant.is_some_and(|g| {
            !principal.trim().is_empty()
                && !device.trim().is_empty()
                && g.principal == principal
                && g.sdk == self.expected
                && g.device == device
                && g.action == action
                && Instant::now() < g.expires_at
        });
        if !allowed {
            return Err(Diagnostic::new("DENIED", device));
        }
        Ok(())
    }

    pub fn read(
        &mut self,
        principal: &str,
        grant: Option<&DeviceGrant>,
    ) -> Result<f64, Diagnostic> {
        self.authorize(principal, grant, DeviceAction::Read)?;
        let value = self.sdk.read()?;
        if !value.is_finite() {
            return Err(Diagnostic::new("NON_FINITE", self.sdk.device_id()));
        }
        Ok(value)
    }

    pub fn write(
        &mut self,
        principal: &str,
        grant: Option<&DeviceGrant>,
        value: f64,
    ) -> Result<(), Diagnostic> {
        self.authorize(principal, grant, DeviceAction::Write)?;
        if !value.is_finite() {
            return Err(Diagnostic::new("NON_FINITE", self.sdk.device_id()));
        }
        self.sdk.write(value)
    }
}

/// A read-only sample SDK. Counters distinguish rejection by the adapter from
/// a request that actually reached the mock.
#[derive(Debug)]
pub struct MockSdk {
    reference: SdkRef,
    device: String,
    reads: usize,
    writes: usize,
}

impl MockSdk {
    pub fn new(device: impl Into<String>) -> Self {
        Self {
            reference: SdkRef {
                id: "mock".into(),
                version: 1,
            },
            device: device.into(),
            reads: 0,
            writes: 0,
        }
    }
}

impl DeviceSdk for MockSdk {
    fn reference(&self) -> &SdkRef {
        &self.reference
    }
    fn device_id(&self) -> &str {
        &self.device
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            read: true,
            write: false,
        }
    }
    fn read(&mut self) -> Result<f64, Diagnostic> {
        self.reads += 1;
        Ok(3.0)
    }
    fn write(&mut self, _value: f64) -> Result<(), Diagnostic> {
        self.writes += 1;
        Err(Diagnostic::new("UNSUPPORTED", &self.device))
    }
}

/// A host-supplied input driver. The host configures its clock and port.
/// Implementations must bound blocking operations by the supplied deadline.
pub trait InputStream: DeviceSdk {
    fn begin_input(&mut self, deadline: Instant) -> Result<(), Diagnostic>;
    fn next_input(&mut self, max: usize, deadline: Instant) -> Result<Vec<f64>, Diagnostic>;
    /// Safe to call after partially failed initialization, including expired grants.
    fn end_input(&mut self) -> Result<(), Diagnostic>;
}
impl<S: InputStream> DeviceAdapter<S> {
    pub fn capture(
        &mut self,
        principal: &str,
        grant: &DeviceGrant,
        count: usize,
        mut consume: impl FnMut(&[f64]) -> Result<(), Diagnostic>,
    ) -> Result<(), Diagnostic> {
        if !(1..=crate::daq::LIMIT).contains(&count) {
            return Err(Diagnostic::new("LIMIT", "capture"));
        }
        self.authorize(principal, Some(grant), DeviceAction::Read)?;
        let outcome = (|| {
            self.sdk.begin_input(grant.expires_at)?;
            let mut remaining = count;
            while remaining > 0 {
                self.authorize(principal, Some(grant), DeviceAction::Read)?;
                let max = remaining.min(256);
                let block = self.sdk.next_input(max, grant.expires_at)?;
                self.authorize(principal, Some(grant), DeviceAction::Read)?;
                if block.is_empty() || block.len() > max || block.iter().any(|x| !x.is_finite()) {
                    return Err(Diagnostic::new("DAQ", "block"));
                }
                consume(&block)?;
                remaining -= block.len();
            }
            Ok(())
        })();
        let cleanup = self.sdk.end_input();
        outcome.and(cleanup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn fixture() -> (DeviceAdapter<MockSdk>, DeviceGrant) {
        let sdk = MockSdk::new("A");
        let grant = DeviceGrant {
            principal: "operator".into(),
            sdk: sdk.reference().clone(),
            device: "A".into(),
            action: DeviceAction::Read,
            expires_at: Instant::now() + Duration::from_secs(60),
        };
        (DeviceAdapter::new(grant.sdk.clone(), sdk), grant)
    }

    #[test]
    fn read_only_capabilities_prevent_even_explicitly_granted_writes() {
        let (mut adapter, mut grant) = fixture();
        assert_eq!(adapter.read("operator", Some(&grant)), Ok(3.0));
        grant.action = DeviceAction::Write;
        assert_eq!(
            adapter
                .write("operator", Some(&grant), 1.0)
                .unwrap_err()
                .code,
            "UNSUPPORTED"
        );
        assert_eq!((adapter.sdk.reads, adapter.sdk.writes), (1, 0));
    }

    #[test]
    fn every_call_checks_identity_scope_action_and_expiry() {
        let (mut adapter, mut grant) = fixture();
        let denied = Err(Diagnostic::new("DENIED", "A"));
        assert_eq!(adapter.read("operator", None), denied);
        assert_eq!(adapter.read("operator", Some(&grant)), Ok(3.0));
        assert_eq!(adapter.read("other", Some(&grant)), denied);
        grant.device = "B".into();
        assert_eq!(adapter.read("operator", Some(&grant)), denied);
        grant.device = "A".into();
        grant.sdk.version = 2;
        assert_eq!(adapter.read("operator", Some(&grant)), denied);
        grant.sdk.version = 1;
        grant.action = DeviceAction::Write;
        assert_eq!(adapter.read("operator", Some(&grant)), denied);
        grant.action = DeviceAction::Read;
        grant.expires_at = Instant::now();
        assert_eq!(adapter.read("operator", Some(&grant)), denied);
        assert_eq!(adapter.sdk.reads, 1);
    }

    #[test]
    fn unsupported_sdk_revision_never_reads() {
        let (mut adapter, grant) = fixture();
        adapter.sdk.reference.version += 1;
        assert_eq!(
            adapter.read("operator", Some(&grant)).unwrap_err().code,
            "UNSUPPORTED"
        );
        assert_eq!(adapter.sdk.reads, 0);
    }
}
