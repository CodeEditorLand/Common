//! # Common::Probe::ToolState: the third-party tool state roots
//!
//! ## Contract
//!
//! - `Table:&[&str]`: home-relative suffixes that hold another tool's
//!   application state (GitLens `~/.gitkraken`, copilot-chat `~/.copilot`, git
//!   config), safe to stat or read outside the workspace.
//! - `MUST` each row be a home-relative suffix with no leading slash
//!   (mechanism: `Path::join` in the consumer).
//!
//! ## Limits
//!
//! - Does not enumerate user-content paths; only application state of tools the
//!   editor probes.
//!
//! Because: `PathSecurity` carved these roots out by hand; one table names the
//! decision for every Element.

/// Home-relative third-party tool state roots.
pub const Table: &[&str] = &[".gitkraken", ".gk", ".copilot", ".config/git"];
