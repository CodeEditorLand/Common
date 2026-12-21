//! # Common::Probe::Diagnostics: the diagnostics/debug environment-variable names
//!
//! ## Contract
//!
//! - `Variable_Disable`, `Variable_DisableUIFixes`, `Variable_Inspect`,
//!   `Variable_Trace`, `Variable_Record`, `Variable_Smoke`,
//!   `Variable_DebugLog`, `Variable_ResearchPreview`, `Variable_RUST_LOG`: the
//!   environment-variable names Mountain's diagnostics, logging and debug gates
//!   read.
//! - `Variables:&[&str]`: every name above in one table.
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

/// Master "disable Land customisations" gate.
pub const Variable_Disable:&str = "Disable";

/// UI/rendering fix gate.
pub const Variable_DisableUIFixes:&str = "DisableUIFixes";

/// DevTools auto-open gate.
pub const Variable_Inspect:&str = "Inspect";

/// Dev-log tag selection list.
pub const Variable_Trace:&str = "Trace";

/// Session log file sink gate.
pub const Variable_Record:&str = "Record";

/// Route smoke-test gate.
pub const Variable_Smoke:&str = "Smoke";

/// Force `debug_log!` on.
pub const Variable_DebugLog:&str = "DebugLog";

/// Force `ResearchPreview!` on.
pub const Variable_ResearchPreview:&str = "ResearchPreview";

/// Standard log-level filter.
pub const Variable_RUST_LOG:&str = "RUST_LOG";

/// Every diagnostics/debug environment-variable name in one table.
pub const Variables:&[&str] = &[
	Variable_Disable,
	Variable_DisableUIFixes,
	Variable_Inspect,
	Variable_Trace,
	Variable_Record,
	Variable_Smoke,
	Variable_DebugLog,
	Variable_ResearchPreview,
	Variable_RUST_LOG,
];
