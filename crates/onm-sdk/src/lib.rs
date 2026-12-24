//! Declarative, versioned graph extensions. Inspection never invokes an engine.
//! Device access is separate and is not available to pure graph packages.
#![forbid(unsafe_code)]
pub mod acquisition;
pub mod authorization;
pub mod compat;
pub mod daq;
pub mod device;
pub mod environment;
pub mod frame_sequence;
mod help;
pub mod instrument;
pub use help::subgraph_help;
mod package;
pub mod project_path;
mod registry;
pub mod synchronized;
pub mod target_plan;
pub use package::{Package, Signature, pack};
pub use registry::Registry;
