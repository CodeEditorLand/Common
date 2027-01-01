//! # Common::LifecyclePhase::Row: one VS Code lifecycle phase
//!
//! ## Contract
//!
//! - `Row`: the single record type shared by Rest's `Fact::LifecyclePhase`
//!   collector and any consumer of `Generated/Fact/lifecyclePhase.json`: `Name`
//!   (the enum member name, e.g. `Starting`), `Value` (the numeric enum value)
//!   and `Origin` (`<file>:<line>` of the declaring member).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `LifecyclePhase` member.
//!
//! ## Limits
//!
//! - Holds no derivation logic: the collector fills it from source.
//!
//! Because: the lifecycle phases are declared in VS Code, not here; this
//! record only carries the reflected facts.

/// One lifecycle phase row reflected from VS Code's `LifecyclePhase` enum.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The enum member name (e.g. `Starting`, `Ready`, `Restored`,
	/// `Eventually`).
	pub Name: String,

	/// The numeric enum value declared upstream.
	pub Value: u32,

	/// The upstream origin: `<file>:<line>`.
	pub Origin: String,
}
