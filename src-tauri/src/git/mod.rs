//! Read-only Git support for project commit history.
//!
//! `types` holds serializable DTOs and URL validation, `engine_git2` is the
//! only file importing git2, and `commands` exposes the Tauri IPC surface.
//! Application modules do not depend on Git internals.

pub(crate) mod commands;
pub(crate) mod engine_git2;
pub(crate) mod types;
