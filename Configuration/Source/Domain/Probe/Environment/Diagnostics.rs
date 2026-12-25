//! # Common::Probe::Diagnostics: the diagnostics/debug environment-variable names
//!
//! ## Contract
//!
//! - `Disable::Variable_Disable::Const`,
//!   `Disable::Variable_DisableUIFixes::Const`,
//!   `Disable::Variable_Inspect::Const`, `Trace::Variable_Trace::Const`,
//!   `Trace::Variable_Record::Const`, `Trace::Variable_Smoke::Const`,
//!   `Trace::Variable_DebugLog::Const`,
//!   `Preview::Variable_ResearchPreview::Const`,
//!   `Preview::Variable_RUST_LOG::Const`: the environment-variable names
//!   Mountain's diagnostics, logging and debug gates read.
//! - `Preview::Variables::Const:&[&str]`: every name above in one table.
//! - `MUST` be the one owner of those spellings; Mountain's diagnostics gates,
//!   dev-log sink, log-level resolver and lifecycle setup read these constants,
//!   never re-type the literals (mechanism: consumers reference the constants).
//! - `MUST NOT` own value parsing or truthiness: each consumer keeps its own
//!   semantics (`1`/`true`/`yes`/`on`, non-empty-not-`0`, etc.).
//!
//! ## Limits
//!
//! - Names only: no environment reads, defaults or value interpretation.
//! - `DebugServer` and its ports are owned by `Common::Probe::DebugServer`;
//!   this table does not duplicate them.
//!
//! Because: Mountain read the same diagnostic variable spellings in several
//! files (`Diagnostics`, `DevLog`, `LogLevel`, `AppLifecycle`, `WindowBuild`,
//! `GetEnvironmentPaths`); one shared table keeps them from drifting.

/// customisation and inspection gate variables
pub mod Disable;

/// trace, record, smoke and debug-log variables
pub mod Trace;

/// preview and log-level variables and the full table
pub mod Preview;
