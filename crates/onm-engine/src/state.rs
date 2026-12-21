//! Run-local state. A borrowed slot cannot outlive its owning run.
//! Each slot serializes its own updates, including reset and retirement.
//! Update callbacks should be pure. Nested access is rejected to avoid
//! taking a second slot lock while holding the first.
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

fn validate(ty: Type, value: &Value, key: &str) -> Result<()> {
    let err = |code| Diagnostic::new(code, key);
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
        if !scope.valid() || key.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", key));
        }
        if depth > 100_000 {
            return Err(Diagnostic::new("LIMIT", key));
        }
        validate(ty, &initial, key)?;
        let slots = self.scopes.entry(scope).or_default();
        if slots.contains_key(key) {
            return Err(Diagnostic::new("DUPLICATE_ID", key));
        }
        let initial = Arc::new(initial);
        let current = Snapshot {
            version: 0,
            value: initial.clone(),
        };
        slots.insert(
            key.into(),
            Mutex::new(Some(Slot {
                initial,
                current,
                previous: VecDeque::new(),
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
        self.commit(Some(expected), |_| Ok(value))
    }

    /// Apply one serialized read-modify-write. The callback only sees the
    /// last committed value and cannot change it in place.
    pub fn update(&self, f: impl FnOnce(&Value) -> Result<Value>) -> Result<Snapshot> {
        self.commit(None, f)
    }

    fn commit(
        &self,
        expected: Option<u64>,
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
            let next = Snapshot {
                version,
                value: Arc::new(value),
            };
            if s.depth > 0 {
                if s.previous.len() == s.depth {
                    s.previous.pop_back();
                }
                s.previous.push_front(s.current.clone());
            }
            s.current = next.clone();
            Ok(next)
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
