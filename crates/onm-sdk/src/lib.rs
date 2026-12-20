//! Declarative, versioned graph extensions. Inspection never invokes an engine.
//! Device access is separate and is not available to pure graph packages.
#![forbid(unsafe_code)]
pub mod compat;
pub mod device;
pub mod environment;
mod package;
mod registry;
pub use package::{Package, Signature, pack};
pub use registry::Registry;
