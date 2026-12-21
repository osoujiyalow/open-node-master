//! Synchronous typed dispatch within one run. A fire snapshots its recipients
//! in registration order. Subscription edits during delivery affect later fires.
use crate::state::validate;
use onm_core::{Diagnostic, Numeric, Type, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{Arc, Mutex, Weak},
};

type Result<T> = std::result::Result<T, Diagnostic>;

#[derive(Debug)]
pub struct Delivery<'a> {
    pub id: u64,
    pub subscription: u64,
    pub source: &'a str,
    pub target: &'a str,
    pub old: Option<&'a Value>,
    pub value: &'a Value,
}

/// Owned snapshot for a wait that may be polled after dispatch returns.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnedDelivery {
    pub id: u64,
    pub subscription: u64,
    pub source: String,
    pub target: String,
    pub old: Option<Arc<Value>>,
    pub value: Arc<Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WaitOutcome {
    Event(Arc<OwnedDelivery>),
    Timeout,
    Closed(u64),
    Cancelled,
    Exit,
}

#[derive(Debug)]
enum Status {
    Pending,
    // None after the consumer takes the result.
    Finished(Option<WaitOutcome>),
}

#[derive(Debug)]
struct PendingWait {
    subscriptions: BTreeSet<u64>,
    deadline_ns: Option<u64>,
    status: Mutex<Status>,
}

impl PendingWait {
    fn finish(&self, outcome: WaitOutcome) -> bool {
        let mut status = self.status.lock().unwrap_or_else(|e| e.into_inner());
        if !matches!(*status, Status::Pending) {
            return false;
        }
        *status = Status::Finished(Some(outcome));
        true
    }

    fn pending(&self) -> bool {
        matches!(
            *self.status.lock().unwrap_or_else(|e| e.into_inner()),
            Status::Pending
        )
    }
}

/// One-shot CTL-006 wait. Clones share a single result and cancellation identity.
/// No worker or timer thread is required, including on WebAssembly.
#[must_use]
#[derive(Clone, Debug)]
pub struct EventWait(Arc<PendingWait>);

impl EventWait {
    /// Return the result once, or None if pending or already taken.
    pub fn take(&self) -> Option<WaitOutcome> {
        let mut status = self.0.status.lock().unwrap_or_else(|e| e.into_inner());
        match &mut *status {
            Status::Pending => None,
            Status::Finished(result) => result.take(),
        }
    }

    pub fn cancel(&self) -> bool {
        self.0.finish(WaitOutcome::Cancelled)
    }

    pub fn exit(&self) -> bool {
        self.0.finish(WaitOutcome::Exit)
    }
}

#[derive(Default)]
pub struct EventBus {
    sources: BTreeMap<String, Type>,
    subscriptions: BTreeMap<u64, (String, Arc<str>)>,
    sequence: u64,
    now_ns: u64,
    waits: Vec<Weak<PendingWait>>,
    active: BTreeSet<String>,
    suppressed: BTreeSet<String>,
}

fn check_id(id: &str) -> Result<()> {
    if id.trim().is_empty() {
        return Err(Diagnostic::new("EVENT_EMPTY", id));
    }
    Ok(())
}

// Typed values use decimal strings for transport. Compare their actual
// numbers without converting integers through a floating-point value.
fn equal(a: &Value, b: &Value) -> bool {
    fn same(a: Numeric, b: Numeric) -> bool {
        match (a, b) {
            (Numeric::Int(x), Numeric::Int(y)) => x == y,
            (Numeric::Float(x), Numeric::Float(y)) => x == y,
            _ => false,
        }
    }
    match (a, b) {
        (Value::Vector(x), Value::Vector(y)) => {
            x.values.len() == y.values.len()
                && x.values.iter().zip(&y.values).all(|(a, b)| {
                    match (x.dtype.parse(a), y.dtype.parse(b)) {
                        (Ok(a), Ok(b)) => same(a, b),
                        _ => false,
                    }
                })
        }
        _ => match (a.numeric(), b.numeric()) {
            (Ok(a), Ok(b)) => same(a, b),
            _ => a == b,
        },
    }
}

impl Drop for EventBus {
    fn drop(&mut self) {
        // A wait may outlive its run. No more dispatch or clock updates
        // are possible once the bus goes away.
        self.resolve(|_| Some(WaitOutcome::Exit));
    }
}

impl EventBus {
    fn next(&mut self, source: &str) -> Result<u64> {
        self.sequence = self
            .sequence
            .checked_add(1)
            .ok_or_else(|| Diagnostic::new("LIMIT", source))?;
        Ok(self.sequence)
    }

    fn lookup(&self, source: &str) -> Result<Type> {
        self.sources
            .get(source)
            .copied()
            .ok_or_else(|| Diagnostic::new("EVENT_MISSING", source))
    }

    /// Unknown types cannot be represented by the closed Type enum.
    pub fn define(&mut self, source: &str, ty: Type) -> Result<()> {
        check_id(source)?;
        if self.sources.contains_key(source) {
            return Err(Diagnostic::new("EVENT_DUPLICATE", source));
        }
        let ty = match ty {
            Type::Scalar(k) => k.scalar(),
            other => other,
        };
        self.sources.insert(source.into(), ty);
        Ok(())
    }

    pub fn subscribe(&mut self, source: &str, target: &str) -> Result<u64> {
        self.lookup(source)?;
        check_id(target)?;
        if self
            .subscriptions
            .values()
            .any(|(s, t)| s == source && t.as_ref() == target)
        {
            return Err(Diagnostic::new("EVENT_DUPLICATE", target));
        }
        let id = self.next(source)?;
        self.subscriptions
            .insert(id, (source.into(), target.into()));
        Ok(id)
    }

    pub fn unsubscribe(&mut self, id: u64) -> bool {
        if self.subscriptions.remove(&id).is_none() {
            return false;
        }
        self.resolve(|wait| {
            wait.subscriptions
                .contains(&id)
                .then_some(WaitOutcome::Closed(id))
        });
        true
    }

    /// Wait for any subscription in this bus. Input order and duplicates do
    /// not affect dispatch order. An absent or removed member closes the wait.
    /// Deadlines are absolute nanoseconds on the bus clock, starting at zero.
    /// Advance the clock before emitting events at a new timestamp.
    pub fn wait(&mut self, ids: &[u64], deadline_ns: Option<u64>) -> Result<EventWait> {
        if ids.is_empty() {
            return Err(Diagnostic::new("EVENT_EMPTY", "subscriptions"));
        }
        let wait = Arc::new(PendingWait {
            subscriptions: ids.iter().copied().collect(),
            deadline_ns,
            status: Mutex::new(Status::Pending),
        });
        if let Some(&id) = wait
            .subscriptions
            .iter()
            .find(|id| !self.subscriptions.contains_key(id))
        {
            wait.finish(WaitOutcome::Closed(id));
        } else if deadline_ns.is_some_and(|deadline| deadline <= self.now_ns) {
            wait.finish(WaitOutcome::Timeout);
        } else {
            // Reclaim dropped or cancelled waits before growing the registry.
            if self.waits.len() == self.waits.capacity() {
                self.resolve(|_| None);
            }
            self.waits.push(Arc::downgrade(&wait));
        }
        Ok(EventWait(wait))
    }

    /// Complete all due waits. Moving backwards leaves the clock unchanged.
    pub fn advance_to(&mut self, now_ns: u64) -> Result<()> {
        if now_ns < self.now_ns {
            return Err(Diagnostic::new("TIME_RANGE", "events"));
        }
        self.now_ns = now_ns;
        self.resolve(|wait| {
            wait.deadline_ns
                .filter(|&deadline| deadline <= now_ns)
                .map(|_| WaitOutcome::Timeout)
        });
        Ok(())
    }

    fn resolve(&mut self, mut signal: impl FnMut(&PendingWait) -> Option<WaitOutcome>) {
        self.waits.retain(|entry| {
            let Some(wait) = entry.upgrade() else {
                return false;
            };
            if !wait.pending() {
                return false;
            }
            if let Some(outcome) = signal(&wait) {
                wait.finish(outcome);
                return false;
            }
            true
        });
    }

    pub fn is_suppressed(&self, source: &str) -> bool {
        self.suppressed.contains(source)
    }

    /// Temporarily mute one source. Nested mutes retain the outer scope.
    pub fn suppress<R>(&mut self, source: &str, f: impl FnOnce(&mut Self) -> R) -> Result<R> {
        self.lookup(source)?;
        if !self.suppressed.insert(source.into()) {
            return Ok(f(self));
        }
        let result = catch_unwind(AssertUnwindSafe(|| f(self)));
        self.suppressed.remove(source);
        match result {
            Ok(value) => Ok(value),
            Err(payload) => resume_unwind(payload),
        }
    }

    pub fn emit(
        &mut self,
        source: &str,
        value: Value,
        receive: impl FnMut(&mut Self, &Delivery<'_>),
    ) -> Result<usize> {
        self.dispatch(source, None, value, receive)
    }

    pub fn change(
        &mut self,
        source: &str,
        old: Value,
        new: Value,
        receive: impl FnMut(&mut Self, &Delivery<'_>),
    ) -> Result<usize> {
        self.dispatch(source, Some(old), new, receive)
    }

    fn dispatch(
        &mut self,
        source: &str,
        old: Option<Value>,
        value: Value,
        mut receive: impl FnMut(&mut Self, &Delivery<'_>),
    ) -> Result<usize> {
        let ty = self.lookup(source)?;
        validate(ty, &value, source)?;
        if let Some(previous) = &old {
            validate(ty, previous, source)?;
            if equal(previous, &value) {
                return Ok(0);
            }
        }
        if self.is_suppressed(source) {
            return Ok(0);
        }
        if self.active.contains(source) {
            return Err(Diagnostic::new("EVENT_RECURSION", source));
        }
        if self.active.len() >= 64 {
            return Err(Diagnostic::new("LIMIT", source));
        }
        let id = self.next(source)?;
        let targets: Vec<_> = self
            .subscriptions
            .iter()
            .filter(|(_, (s, _))| s == source)
            .map(|(&sub, (_, target))| (sub, target.clone()))
            .collect();
        // Resolve the same registration snapshot before any callback can
        // unsubscribe, issue a nested fire, or register another wait.
        // Move each payload once. Distinct subscribers share the old/new
        // buffers even for large vectors, and identical waits share metadata.
        let old = old.map(Arc::new);
        let value = Arc::new(value);
        let mut snapshots = BTreeMap::new();
        self.resolve(|wait| {
            // Both collections are ordered by monotonically allocated IDs.
            let (subscription, target) = wait.subscriptions.iter().find_map(|sub| {
                let index = targets.binary_search_by_key(sub, |(id, _)| *id).ok()?;
                Some(&targets[index])
            })?;
            let snapshot = snapshots.entry(*subscription).or_insert_with(|| {
                Arc::new(OwnedDelivery {
                    id,
                    subscription: *subscription,
                    source: source.into(),
                    target: target.to_string(),
                    old: old.clone(),
                    value: Arc::clone(&value),
                })
            });
            Some(WaitOutcome::Event(Arc::clone(snapshot)))
        });
        self.active.insert(source.into());
        let result = catch_unwind(AssertUnwindSafe(|| {
            for (subscription, target) in &targets {
                receive(
                    self,
                    &Delivery {
                        id,
                        subscription: *subscription,
                        source,
                        target,
                        old: old.as_deref(),
                        value: &value,
                    },
                );
            }
        }));
        self.active.remove(source);
        if let Err(payload) = result {
            resume_unwind(payload);
        }
        Ok(targets.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Value::{Bool, Number};
    use onm_core::{Kind, Scalar, Vector};

    fn setup() -> EventBus {
        let mut bus = EventBus::default();
        for key in ["温度", "湿度"] {
            bus.define(key, Type::Number).unwrap();
            bus.subscribe(key, "表示").unwrap();
        }
        bus
    }

    #[test]
    fn registration_and_snapshot_are_source_specific() {
        let mut bus = setup();
        assert_eq!(
            bus.define(" ", Type::Number).unwrap_err().code,
            "EVENT_EMPTY"
        );
        assert_eq!(
            bus.define("温度", Type::Bool).unwrap_err().code,
            "EVENT_DUPLICATE"
        );
        assert_eq!(
            bus.subscribe("温度", "表示").unwrap_err().code,
            "EVENT_DUPLICATE"
        );
        assert_eq!(
            bus.subscribe("気圧", "表示").unwrap_err().code,
            "EVENT_MISSING"
        );
        let log = bus.subscribe("温度", "記録").unwrap();
        let mut received = vec![];
        assert_eq!(
            bus.emit("温度", Number(25.), |b, d| {
                assert_eq!(d.source, "温度");
                assert_eq!(d.value, &Number(25.));
                assert!(d.old.is_none());
                received.push((d.target.to_owned(), d.id));
                if d.target == "表示" {
                    assert!(b.unsubscribe(log));
                    assert!(!b.unsubscribe(log));
                } else {
                    assert_eq!(d.subscription, log);
                }
            })
            .unwrap(),
            2
        );
        let first = received[0].1;
        assert_eq!(received, [("表示".into(), first), ("記録".into(), first)]);
        assert_eq!(
            bus.emit("温度", Number(26.), |_, d| {
                assert_eq!(d.target, "表示");
                assert_ne!(d.id, first);
            })
            .unwrap(),
            1
        );
    }

    #[test]
    fn invalid_payload_never_reaches_any_subscriber() {
        let mut bus = setup();
        bus.subscribe("温度", "記録").unwrap();
        let never = |_: &mut EventBus, _: &Delivery<'_>| panic!();
        assert_eq!(
            bus.emit("温度", Bool(true), never).unwrap_err().code,
            "TYPE"
        );
        assert_eq!(
            bus.change("温度", Bool(true), Number(1.), never)
                .unwrap_err()
                .code,
            "TYPE"
        );
        assert_eq!(
            bus.emit("温度", Number(f64::NAN), never).unwrap_err().code,
            "NON_FINITE"
        );
    }

    #[test]
    fn equal_changes_use_exact_typed_values() {
        let mut bus = setup();
        let num = |s: &str| {
            Value::Typed(Scalar {
                dtype: Kind::U64,
                value: s.into(),
            })
        };
        let samples = |s: &str| {
            Value::Vector(Vector {
                dtype: Kind::F32,
                values: vec![s.into()],
            })
        };
        bus.define("count", Type::Scalar(Kind::U64)).unwrap();
        bus.subscribe("count", "log").unwrap();
        bus.define("wave", Type::Vector(Kind::F32)).unwrap();
        bus.subscribe("wave", "log").unwrap();
        assert_eq!(
            bus.change("count", num("01"), num("1"), |_, _| panic!())
                .unwrap(),
            0
        );
        assert_eq!(
            bus.change("wave", samples("1.0"), samples("1"), |_, _| panic!())
                .unwrap(),
            0
        );
        assert_eq!(
            bus.change(
                "count",
                num("9007199254740992"),
                num("9007199254740993"),
                |_, d| {
                    assert_eq!(d.old, Some(&num("9007199254740992")));
                    assert_eq!(d.value, &num("9007199254740993"));
                }
            )
            .unwrap(),
            1
        );
    }

    #[test]
    fn recursive_change_is_rejected_and_later_delivery_recovers() {
        let mut bus = setup();
        bus.change("温度", Number(0.), Number(1.), |bus, _| {
            bus.emit("湿度", Number(2.), |bus, _| {
                assert_eq!(
                    bus.change("温度", Number(1.), Number(2.), |_, _| panic!())
                        .unwrap_err()
                        .code,
                    "EVENT_RECURSION"
                );
            })
            .unwrap();
        })
        .unwrap();
        assert!(
            catch_unwind(AssertUnwindSafe(|| bus.emit(
                "温度",
                Number(2.),
                |_, _| panic!()
            )))
            .is_err()
        );
        assert_eq!(bus.emit("温度", Number(2.), |_, _| {}).unwrap(), 1);
    }

    #[test]
    fn targeted_suppression_survives_nested_scopes_and_unwind() {
        let mut bus = setup();
        bus.suppress("温度", |bus| {
            bus.suppress("温度", |_| {}).unwrap();
            assert!(bus.is_suppressed("温度"));
            assert_eq!(
                bus.change("温度", Number(0.), Number(1.), |_, _| panic!())
                    .unwrap(),
                0
            );
            assert_eq!(bus.emit("湿度", Number(2.), |_, _| {}).unwrap(), 1);
        })
        .unwrap();
        assert!(catch_unwind(AssertUnwindSafe(|| bus.suppress("温度", |_| panic!()))).is_err());
        assert_eq!(
            bus.change("温度", Number(1.), Number(2.), |_, _| {})
                .unwrap(),
            1
        );
    }
}
