//! # IPC::DTO::HealthStatus: IPC health-status data transfer objects
//!
//! ## Contract
//!
//! - Declares `SeverityLevel`, the ordered severity ladder shared by health
//!   issues and health monitors.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `SeverityLevel` owns the enum and
//!   its ordering.

/// Severity of a health issue.
pub mod SeverityLevel {
	//! # IPC::DTO::HealthStatus::SeverityLevel: severity ladder
	//!
	//! ## Contract
	//!
	//! - `HealthStatusSeverityLevel`: severity ladder `Low` < `Medium` < `High`
	//!   < `Critical` (derived `Ord`), so callers compare severities with `<` /
	//!   `>`.
	//! - `MUST` serialize the variant names verbatim (`Low`, `Medium`, `High`,
	//!   `Critical`), matching the Mountain
	//!   `IPC::Common::HealthStatus::SeverityLevel::HealthStatusSeverityLevel`
	//!   wire.
	//!
	//! ## Limits
	//!
	//! - Carries no numeric weight; the health monitor owns the penalty table.

	/// Severity of a health issue, ordered from `Low` to `Critical`.
	#[derive(
		Debug,
		Clone,
		Copy,
		PartialEq,
		Eq,
		PartialOrd,
		Ord,
		Serialize,
		Deserialize,
	)]
	pub enum HealthStatusSeverityLevel {
		/// Lowest severity.
		Low,

		/// Moderate severity.
		Medium,

		/// High severity.
		High,

		/// Highest severity.
		Critical,
	}

	use serde::{Deserialize, Serialize};
}
