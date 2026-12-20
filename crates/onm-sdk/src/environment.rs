//! EXT-001: select Python environments using registered metadata only.
//! No probing, PATH search, interpreter launch or module import occurs here.
use onm_core::Diagnostic;
use std::{collections::BTreeMap, path::PathBuf};

/// Declared Python (major, minor) version. The registration host supplies it.
pub type PythonVersion = (u16, u16);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionRange {
    pub min: PythonVersion,
    pub max: PythonVersion,
}

impl VersionRange {
    pub fn exact(version: PythonVersion) -> Self {
        Self {
            min: version,
            max: version,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvInfo {
    pub id: String,
    pub version: PythonVersion,
    pub root: PathBuf,
    pub executable: PathBuf,
}

/// A reference to immutable registration data, not permission to run a process.
pub type EnvRef<'a> = &'a EnvInfo;

#[derive(Debug, Default)]
pub struct EnvironmentRegistry {
    entries: BTreeMap<String, EnvInfo>,
}

impl EnvironmentRegistry {
    /// Verify path kinds once during registration. Preserve the supplied absolute
    /// executable path because a virtual environment may use a symlink.
    pub fn register(&mut self, info: EnvInfo) -> Result<(), Diagnostic> {
        if info.id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", "id"));
        }
        if self.entries.contains_key(&info.id) {
            return Err(Diagnostic::new("DUPLICATE_ID", &info.id));
        }
        if !info.root.is_absolute() || !info.root.is_dir() {
            return Err(Diagnostic::new("ENV_PATH", "root"));
        }
        if !info.executable.is_absolute() || !info.executable.is_file() {
            return Err(Diagnostic::new("ENV_PATH", "executable"));
        }
        self.entries.insert(info.id.clone(), info);
        Ok(())
    }

    /// Require an exact ID and an inclusive version interval. Selection never
    /// checks the filesystem again and never falls back to another environment.
    pub fn select(&self, id: &str, range: VersionRange) -> Result<EnvRef<'_>, Diagnostic> {
        let info = self
            .entries
            .get(id)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_ENV", id))?;
        if !(range.min..=range.max).contains(&info.version) {
            return Err(Diagnostic::new("ENV_VERSION", id));
        }
        Ok(info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The test binary supplies an existing file. Registration inspects only its
    // metadata, so the tests require neither Python nor an actual virtualenv.
    fn sample(id: &str, version: PythonVersion) -> EnvInfo {
        let executable = std::env::current_exe().unwrap();
        EnvInfo {
            id: id.into(),
            version,
            root: executable.parent().unwrap().into(),
            executable,
        }
    }

    #[test]
    fn field_errors_leave_the_id_unregistered() {
        let mut registry = EnvironmentRegistry::default();
        let a = sample("A", (3, 11));
        let mut bad = a.clone();
        bad.root = bad.executable.clone();
        assert_eq!(
            registry.register(bad),
            Err(Diagnostic::new("ENV_PATH", "root"))
        );
        let mut bad = a.clone();
        bad.executable = bad.root.clone();
        assert_eq!(
            registry.register(bad),
            Err(Diagnostic::new("ENV_PATH", "executable"))
        );
        assert_eq!(
            registry.select("A", VersionRange::exact((3, 11))),
            Err(Diagnostic::new("UNKNOWN_ENV", "A"))
        );
        registry.register(a).unwrap();
    }

    #[test]
    fn pin_by_id_and_version_without_fallback_or_replacement() {
        let mut registry = EnvironmentRegistry::default();
        let a = sample("A", (3, 11));
        let b = sample("B", (3, 12));
        registry.register(a.clone()).unwrap();
        registry.register(b.clone()).unwrap();
        let requested = VersionRange::exact((3, 12));
        assert_eq!(
            registry.select("A", requested),
            Err(Diagnostic::new("ENV_VERSION", "A"))
        );
        assert_eq!(registry.select("B", requested), Ok(&b));
        assert_eq!(
            registry.select("unknown", requested),
            Err(Diagnostic::new("UNKNOWN_ENV", "unknown"))
        );
        assert_eq!(
            registry.register(sample("A", (3, 12))),
            Err(Diagnostic::new("DUPLICATE_ID", "A"))
        );
        let both = VersionRange {
            min: (3, 11),
            max: (3, 12),
        };
        assert_eq!(registry.select("A", both), Ok(&a));
        assert_eq!(registry.select("B", both), Ok(&b));
        let reversed = VersionRange {
            min: (3, 12),
            max: (3, 11),
        };
        assert_eq!(
            registry.select("A", reversed),
            Err(Diagnostic::new("ENV_VERSION", "A"))
        );
    }
}
