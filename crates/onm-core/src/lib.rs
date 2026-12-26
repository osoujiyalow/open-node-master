//! Shared typed graph model, validation and project metadata.
#![forbid(unsafe_code)]
pub mod call_history;
pub mod cycle;
pub mod regression;
pub mod transfer;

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

pub mod build_regions;
pub mod diagnostics;
pub mod enumeration;
mod graph;
mod path;
pub use path::PathStyle;
pub mod i18n;
pub mod recovery;
pub use graph::*;
mod validate;
pub use validate::{
    Direction, PortDecl, PortSignature, TypedPlan, TypedProgram, WireInput, WireIssue,
    arithmetic_wire_issue, bind_implementation, declare_ports, library_types, plan_all,
    plan_all_typed, plan_invocation, public_types, select_implementation, validate,
};
mod project;
pub use project::{Project, parse_unique_json};

pub fn validate_project(project: &Project) -> Result<Program, Diagnostic> {
    validate_project_typed(project).map(Program::from)
}

/// Validate the project once and retain the execution metadata.
pub fn validate_project_typed(project: &Project) -> Result<TypedProgram, Diagnostic> {
    project::check_version(project.schema_version)?;
    project::check_operations(project.schema_version, &project.graph, &project.subgraphs)?;
    plan_all_typed(&project.graph, &project.subgraphs)
}

mod numeric;
pub use numeric::*;
