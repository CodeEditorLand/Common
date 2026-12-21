//! # Probe: the optional-probe and tool-state decisions
//!
//! ## Contract
//!
//! - Declares `Benign` (the path substrings an `ENOENT` probe on which is
//!   benign noise) and `ToolState` (the home-relative third-party tool state
//!   roots a read or stat may touch).
//! - `MUST` be the one owner of those decisions; Mountain's
//!   `IPC::DevLog::IsBenignEnoent` and `Environment::Utility::PathSecurity`
//!   read them, never re-list (mechanism: both consumers iterate these tables).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Benign` and `ToolState` own the
//!   rows.
//!
//! Because: these are Land's policy decisions about which editor probes and
//! which other tools' state are safe; one shared table keeps every Element's
//! copy from drifting.

/// The optional-probe substrings an `ENOENT` on is benign noise.
pub mod Benign;

/// The home-relative third-party tool state roots a read or stat may touch.
pub mod ToolState;
