//! IDE-005. Native project paths, independent of the working directory.
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    /// The caller must supply an absolute base directory.
    BaseNotAbsolute,
    /// The relative path is rooted or would introduce a new path prefix.
    NotRelative,
}

/// Resolve a project path lexically, without checking existence or following
/// symbolic links. An empty relative path selects the normalized base.
/// Parent components can leave the base directory, stopping at the filesystem
/// root. This is **not** a sandbox or a filesystem authorization check.
///
/// Names and separators follow the host platform. In particular Windows drive
/// references such as `C:child` are not accepted as relative paths.
pub fn resolve_relative(base: &Path, relative: &Path) -> Result<PathBuf, PathError> {
    if !base.is_absolute() {
        return Err(PathError::BaseNotAbsolute);
    }
    let mut result = PathBuf::new();
    for (path, is_base) in [(base, true), (relative, false)] {
        for part in path.components() {
            match part {
                Component::Prefix(_) | Component::RootDir if !is_base => {
                    return Err(PathError::NotRelative);
                }
                Component::Prefix(_) | Component::RootDir => result.push(part.as_os_str()),
                Component::CurDir => {}
                Component::ParentDir => {
                    // PathBuf::pop leaves a volume or share root intact.
                    result.pop();
                }
                Component::Normal(name) => {
                    // An embedded Windows drive name can become a prefix when
                    // pushed on its own. Never allow push to replace the root.
                    #[cfg(windows)]
                    if matches!(
                        Path::new(name).components().next(),
                        Some(Component::Prefix(_))
                    ) {
                        return Err(PathError::NotRelative);
                    }
                    result.push(name);
                }
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_relative_base() {
        assert_eq!(
            resolve_relative(Path::new("p/src"), Path::new("../lib/a")),
            Err(PathError::BaseNotAbsolute)
        );
    }

    #[cfg(unix)]
    #[test]
    fn lexical_resolution_clamps_at_root() {
        let base = Path::new("/p/./old/../src");
        for (child, expected) in [
            ("../lib/a", "/p/lib/a"),
            ("./../lib//測定.onm", "/p/lib/測定.onm"),
            ("", "/p/src"),
            ("../../../data", "/data"),
            ("../../../../", "/"),
        ] {
            assert_eq!(
                resolve_relative(base, Path::new(child)).unwrap(),
                Path::new(expected)
            );
        }
        assert_eq!(
            resolve_relative(base, Path::new("/other")),
            Err(PathError::NotRelative)
        );
    }

    #[cfg(unix)]
    #[test]
    fn preserves_non_utf8_and_native_names() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let path = resolve_relative(
            Path::new(OsStr::from_bytes(b"/p/\xfe/src")),
            Path::new(OsStr::from_bytes(b"../a:b\\\xff")),
        )
        .unwrap();
        assert_eq!(path.as_os_str().as_bytes(), b"/p/\xfe/a:b\\\xff");
    }

    #[cfg(windows)]
    #[test]
    fn windows_drive_and_unc_roots_are_preserved() {
        for (base, child, expected) in [
            (r"C:\p\src", "../lib/a", r"C:\p\lib\a"),
            (r"C:\p\src", r"..\..\..\a", r"C:\a"),
            (r"\\host\share\src", r"..\..\a", r"\\host\share\a"),
            (r"\\?\C:\p\src", r"..\lib\a", r"\\?\C:\p\lib\a"),
        ] {
            assert_eq!(
                resolve_relative(Path::new(base), Path::new(child)).unwrap(),
                Path::new(expected)
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn rejects_windows_prefixes_and_rooted_paths() {
        let base = Path::new(r"C:\p\src");
        for child in [
            r"C:local",
            r"D:\other",
            r"\rooted",
            "/rooted",
            r"\\host\share\a",
            r"\\?\D:\path",
            r"sub\D:other",
            r".\C:\file",
        ] {
            assert_eq!(
                resolve_relative(base, Path::new(child)),
                Err(PathError::NotRelative),
                "{child}"
            );
        }
    }
}
