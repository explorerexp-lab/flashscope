//! Shared build identity for FlashScope frontends. No device access.

/// Workspace release identifier, independent of the report schema version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod policy;
pub mod summary;
