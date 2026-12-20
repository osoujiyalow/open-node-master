//! ADD-002: host compatibility is metadata, not permission to activate a plugin.
use onm_core::Diagnostic;
use std::{collections::BTreeSet, ops::Range};

/// Numeric major, minor and patch components, compared lexicographically.
pub type Version = [u32; 3];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Compatibility {
    pub compatible: bool,
    pub version_supported: bool,
    /// Required features unavailable on this host, in stable name order.
    pub missing: Vec<String>,
}

/// The extension's lower bound is inclusive and its upper bound is exclusive.
/// Absent metadata and empty or reversed ranges cannot establish compatibility.
pub fn check(
    supported: Option<Range<Version>>,
    host: Option<Version>,
    required: &BTreeSet<String>,
    available: &BTreeSet<String>,
) -> Result<Compatibility, Diagnostic> {
    let supported = supported
        .filter(|range| !range.is_empty())
        .ok_or_else(|| Diagnostic::new("VERSION", "supported"))?;
    let version_supported =
        supported.contains(&host.ok_or_else(|| Diagnostic::new("VERSION", "host"))?);
    let missing: Vec<_> = required.difference(available).cloned().collect();
    Ok(Compatibility {
        compatible: version_supported && missing.is_empty(),
        version_supported,
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_both_supported_version_and_all_features() {
        let available = BTreeSet::from(["Y".to_owned()]);
        let versions = [1, 0, 0]..[2, 0, 0];
        for (version, expected) in [
            ([0, 99, 99], false),
            ([1, 0, 0], true),
            ([1, 10, 3], true),
            ([2, 0, 0], false),
        ] {
            let result = check(
                Some(versions.clone()),
                Some(version),
                &available,
                &available,
            )
            .unwrap();
            assert_eq!(result.compatible, expected);
            assert_eq!(result.version_supported, expected);
            assert!(result.missing.is_empty());
        }
        let required = BTreeSet::from(["Z".to_owned(), "Y".to_owned(), "X".to_owned()]);
        for version in [[1, 0, 0], [2, 0, 0]] {
            let result =
                check(Some(versions.clone()), Some(version), &required, &available).unwrap();
            assert!(!result.compatible);
            assert_eq!(result.missing, ["X", "Z"]);
        }
    }

    #[test]
    fn unknown_or_malformed_versions_are_not_activation_decisions() {
        let empty = BTreeSet::new();
        let v = [1, 0, 0];
        for range in [None, Some(v..v), Some([2, 0, 0]..v)] {
            assert_eq!(
                check(range, Some(v), &empty, &empty),
                Err(Diagnostic::new("VERSION", "supported"))
            );
        }
        assert_eq!(
            check(Some(v..[2, 0, 0]), None, &empty, &empty),
            Err(Diagnostic::new("VERSION", "host"))
        );
    }
}
