//! # Profile::Layout::Runtime: app-data runtime path fragments
//!
//! ## Contract
//!
//! - `LogsDirectory::Const`: the app-data-relative log root (`logs`) shared by
//!   the startup directory preparation, the environment descriptor, the dev-log
//!   sink and the harness.
//!
//! ## Limits
//!
//! - Owns the relative root only; the session timestamp subdirectory is
//!   composed by the consumer (`DevLog::SessionTimestamp`).

/// The app-data-relative log root.
pub mod LogsDirectory {
	/// The app-data-relative log root.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::LogsDirectory);
}
