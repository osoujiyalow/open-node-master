//! Shared typed graph model, validation and project metadata.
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

pub mod diagnostics;
pub mod enumeration;
mod graph;
mod path;
pub use path::PathStyle;
pub mod i18n;
pub mod recovery;
pub use graph::*;
mod validate;
pub use validate::{plan_all, public_types, validate};
mod project;
pub use project::{Project, parse_unique_json};

pub fn validate_project(project: &Project) -> Result<Program, Diagnostic> {
    project::check_version(project.schema_version)?;
    project::check_operations(project.schema_version, &project.graph, &project.subgraphs)?;
    plan_all(&project.graph, &project.subgraphs)
}

mod numeric;
pub use numeric::*;
