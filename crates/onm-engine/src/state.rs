//! Run-local state. A borrowed slot cannot outlive its owning run.
//! Each slot serializes its own updates, including reset and retirement.
//! Update callbacks should be pure. Nested access is rejected to avoid
//! taking a second slot lock while holding the first.
use crate::BYTE_BUDGET;
use onm_core::{Diagnostic, GraphRef, Type, Value};
use std::{
    cell::Cell,
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    Local(String),
    Shared,
    Instance { graph: GraphRef, instance: String },
}

impl Scope {
    fn valid(&self) -> bool {
        match self {
            Scope::Local(id) => !id.trim().is_empty(),
            Scope::Shared => true,
            Scope::Instance { graph, instance } => {
                !graph.id.trim().is_empty() && !instance.trim().is_empty()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub version: u64,
    pub value: Arc<Value>,
}

struct Slot {
    initial: Arc<Value>,
    current: Snapshot,
    previous: VecDeque<Snapshot>,
    depth: usize,
    retained: usize,
}

// Per-slot dynamic buffer budget. Count spare capacity too, so a short
// string backed by a very large allocation cannot bypass the limit.
// Snapshot metadata is bounded separately by depth. External Arc owners
// are responsible for any snapshots they keep after eviction.
fn storage(value: &Value) -> usize {
    fn buffers(values: &Vec<String>) -> usize {
        values
            .iter()
            .fold(values.capacity() * size_of::<String>(), |bytes, s| {
                bytes.saturating_add(s.capacity())
            })
    }
    match value {
        Value::Text(s) | Value::IndexOption { index: Some(s) } => s.capacity(),
        Value::Array(xs) => xs.capacity() * size_of::<f64>(),
        Value::Typed(x) => x.value.capacity(),
        Value::Set { set } => buffers(&set.values),
        Value::BoolSet { bool_set } => bool_set.capacity() * size_of::<bool>(),
        Value::Bytes { bytes } => bytes.capacity(),
        Value::Timestamp { seconds, .. } => seconds.capacity(),
        Value::Path { text, .. } => text.capacity(),
        Value::BitSet { bits, .. } => bits.capacity(),
        Value::Fixed { raw, decimal, .. } => raw.capacity().saturating_add(decimal.capacity()),
        Value::Complex {
            real, imaginary, ..
        } => real.capacity().saturating_add(imaginary.capacity()),
        Value::RngState { method, state, .. } => method.capacity().saturating_add(state.capacity()),
        Value::Vector(v) => buffers(&v.values),
        Value::BoolTensor { shape, values } => {
            buffers(shape).saturating_add(values.capacity() * size_of::<bool>())
        }
        Value::Tensor(t) => buffers(&t.shape).saturating_add(buffers(&t.data.values)),
        _ => 0,
    }
}

fn charge(retained: usize, value: &Value, key: &str) -> Result<usize> {
    retained
        .checked_add(storage(value))
        .filter(|bytes| *bytes <= BYTE_BUDGET)
        .ok_or_else(|| Diagnostic::new("LIMIT", key))
}

impl Slot {
    fn after_commit(&self, value: &Value, key: &str) -> Result<usize> {
        let evicted = if self.depth == 0 {
            Some(&self.current)
        } else if self.previous.len() == self.depth {
            self.previous.back()
        } else {
            None
        };
        // The original allocation is kept for reset even if evicted.
        let freed = evicted
            .filter(|s| !Arc::ptr_eq(&s.value, &self.initial))
            .map_or(0, |s| storage(&s.value));
        charge(self.retained - freed, value, key)
    }
}

type Entry = Mutex<Option<Slot>>;
type Result<T> = std::result::Result<T, Diagnostic>;

/// Construct one registry at the start of each execution. No process-global
/// state or automatic persistence is involved.
#[derive(Default)]
pub struct StateRun {
    scopes: BTreeMap<Scope, BTreeMap<String, Entry>>,
}

thread_local! {
    static IN_UPDATE: Cell<bool> = const {Cell::new(false)};
}

struct CallbackGuard;
impl Drop for CallbackGuard {
    fn drop(&mut self) {
        IN_UPDATE.set(false);
    }
}

pub(crate) fn validate(ty: Type, value: &Value, key: &str) -> Result<()> {
    let err = |code| Diagnostic::new(code, key);
    if ty == Type::Enum {
        return Err(err("ENUM_TYPE"));
    }
    if value.ty() != ty {
        return Err(err("TYPE"));
    }
    value.check_typed().map_err(err)?;
    match value {
        Value::Number(x) if !x.is_finite() => Err(err("NON_FINITE")),
        Value::Array(xs) if xs.len() > 1_000_000 => Err(err("LIMIT")),
        Value::Array(xs) if xs.iter().any(|x| !x.is_finite()) => Err(err("NON_FINITE")),
        Value::Text(t) if t.len() > 16 * 1024 * 1024 => Err(err("LIMIT")),
        _ => Ok(()),
    }
}

impl StateRun {
    /// Define slots before launching workers. No implicit replacement of
    /// existing or retired slots within a run.
    pub fn define(
        &mut self,
        scope: Scope,
        key: &str,
        ty: Type,
        initial: Value,
        depth: usize,
    ) -> Result<()> {
        self.define_with_history(scope, key, ty, initial, depth, Vec::new())
    }

    /// Seed delays in chronological order, oldest first. The last seed
    /// is delay 1. Validate every seed and retain only the newest depth.
    /// All initial samples have version zero because no write has occurred.
    /// Reset clears the entire history, including any remaining seed.
    pub fn define_with_history(
        &mut self,
        scope: Scope,
        key: &str,
        ty: Type,
        initial: Value,
        depth: usize,
        seed: Vec<Value>,
    ) -> Result<()> {
        if !scope.valid() || key.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", key));
        }
        if depth > 100_000 {
            return Err(Diagnostic::new("LIMIT", key));
        }
        validate(ty, &initial, key)?;
        if self
            .scopes
            .get(&scope)
            .is_some_and(|slots| slots.contains_key(key))
        {
            return Err(Diagnostic::new("DUPLICATE_ID", key));
        }
        let mut retained = charge(0, &initial, key)?;
        let mut previous = VecDeque::new();
        for value in seed.into_iter().rev() {
            validate(ty, &value, key)?;
            if previous.len() < depth {
                retained = charge(retained, &value, key)?;
                previous.push_back(Snapshot {
                    version: 0,
                    value: Arc::new(value),
                });
            }
        }
        let initial = Arc::new(initial);
        let current = Snapshot {
            version: 0,
            value: initial.clone(),
        };
        self.scopes.entry(scope).or_default().insert(
            key.into(),
            Mutex::new(Some(Slot {
                initial,
                current,
                previous,
                retained,
                depth,
            })),
        );
        Ok(())
    }

    /// Resolve only in the requested scope. A missing local never falls back
    /// to a shared slot of the same name.
    pub fn bind(&self, scope: &Scope, key: &str) -> Result<Handle<'_>> {
        let (name, entry) = self
            .scopes
            .get(scope)
            .and_then(|s| s.get_key_value(key))
            .ok_or_else(|| Diagnostic::new("STATE_MISSING", key))?;
        let handle = Handle { key: name, entry };
        handle.access(|_| Ok(()))?;
        Ok(handle)
    }
}

enum CommitResult {
    Previous,
    Current,
}

#[derive(Clone, Copy)]
pub struct Handle<'a> {
    key: &'a str,
    entry: &'a Entry,
}
impl Handle<'_> {
    fn access<T>(&self, f: impl FnOnce(&mut Slot) -> Result<T>) -> Result<T> {
        if IN_UPDATE.get() {
            return Err(Diagnostic::new("STATE_NESTED", self.key));
        }
        // A panicking callback has not committed anything. Recover the prior snapshot.
        let mut entry = self.entry.lock().unwrap_or_else(|e| e.into_inner());
        let slot = entry
            .as_mut()
            .ok_or_else(|| Diagnostic::new("STATE_MISSING", self.key))?;
        f(slot)
    }

    pub fn read(&self) -> Result<Snapshot> {
        self.access(|s| Ok(s.current.clone()))
    }

    /// Delay zero reads the current value. Missing history is distinct from zero.
    pub fn delayed(&self, delay: usize) -> Result<Option<Snapshot>> {
        self.access(|s| {
            Ok(if delay == 0 {
                Some(s.current.clone())
            } else {
                s.previous.get(delay - 1).cloned()
            })
        })
    }

    /// Compare and set rejects stale writers even if the value has returned
    /// to a prior value after reset.
    pub fn set(&self, expected: u64, value: Value) -> Result<Snapshot> {
        self.commit(Some(expected), CommitResult::Current, |_| Ok(value))
    }

    /// Apply one serialized read-modify-write. The callback only sees the
    /// last committed value and cannot change it in place.
    pub fn update(&self, f: impl FnOnce(&Value) -> Result<Value>) -> Result<Snapshot> {
        self.commit(None, CommitResult::Current, f)
    }

    /// Atomically replace the current sample and return the one it displaced.
    /// This also works with history depth zero. The first call after reset
    /// returns the initial value at the reset version.
    pub fn feedback(&self, next: Value) -> Result<Snapshot> {
        self.commit(None, CommitResult::Previous, |_| Ok(next))
    }

    fn commit(
        &self,
        expected: Option<u64>,
        result: CommitResult,
        f: impl FnOnce(&Value) -> Result<Value>,
    ) -> Result<Snapshot> {
        self.access(|s| {
            if expected.is_some_and(|v| v != s.current.version) {
                return Err(Diagnostic::new("CONFLICT", self.key));
            }
            let version = s
                .current
                .version
                .checked_add(1)
                .ok_or_else(|| Diagnostic::new("LIMIT", self.key))?;
            let value = {
                IN_UPDATE.set(true);
                let _guard = CallbackGuard;
                f(&s.current.value)?
            };
            validate(s.initial.ty(), &value, self.key)?;
            let retained = s.after_commit(&value, self.key)?;
            let next = Snapshot {
                version,
                value: Arc::new(value),
            };
            let previous = std::mem::replace(&mut s.current, next);
            s.retained = retained;
            let (output, history) = match result {
                CommitResult::Current => (s.current.clone(), previous),
                CommitResult::Previous if s.depth == 0 => return Ok(previous),
                CommitResult::Previous => (previous.clone(), previous),
            };
            if s.depth > 0 {
                if s.previous.len() == s.depth {
                    s.previous.pop_back();
                }
                s.previous.push_front(history);
            }
            Ok(output)
        })
    }

    pub fn reset(&self) -> Result<Snapshot> {
        self.access(|s| {
            let version = s
                .current
                .version
                .checked_add(1)
                .ok_or_else(|| Diagnostic::new("LIMIT", self.key))?;
            s.current = Snapshot {
                version,
                value: s.initial.clone(),
            };
            s.previous.clear();
            s.retained = storage(&s.initial);
            Ok(s.current.clone())
        })
    }

    pub fn retire(&self) -> Result<()> {
        if IN_UPDATE.get() {
            return Err(Diagnostic::new("STATE_NESTED", self.key));
        }
        self.entry.lock().unwrap_or_else(|e| e.into_inner()).take();
        Ok(())
    }
}

mod session;
pub use session::{StateSession, Transition};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_tensor_state_charges_spare_capacity_even_when_empty() {
        let values = Vec::<bool>::with_capacity(512);
        let capacity = values.capacity();
        let shape = vec!["0".to_owned()];
        let expected = shape.capacity() * size_of::<String>() + shape[0].capacity() + capacity;
        let v = Value::BoolTensor { shape, values };
        assert_eq!(storage(&v), expected);
        assert_eq!(charge(BYTE_BUDGET - expected, &v, "slot"), Ok(BYTE_BUDGET));
        assert_eq!(
            charge(BYTE_BUDGET - expected + 1, &v, "slot"),
            Err(Diagnostic::new("LIMIT", "slot"))
        );
    }
}
