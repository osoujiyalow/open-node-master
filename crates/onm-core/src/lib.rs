//! ONM Phase 0: shared project metadata, not an execution engine.
#![forbid(unsafe_code)]

/// Working display name. File formats and IDs must not depend on this text.
pub const DISPLAY_NAME: &str = "Open Node Master";

/// The agreed extension, without its leading dot.
pub const PROJECT_EXTENSION: &str = "onm";

/// Build version from Cargo workspace metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_extension_is_stable() {
        assert_eq!(PROJECT_EXTENSION, "onm");
    }

    #[test]
    fn display_name_is_present() {
        assert!(!DISPLAY_NAME.is_empty());
    }
}
pub mod graph;
