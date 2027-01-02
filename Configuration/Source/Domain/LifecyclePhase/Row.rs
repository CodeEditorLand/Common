//! # Common::LifecyclePhase::Row: one VS Code lifecycle phase
//!
//! ## Contract
//!
//! - `Row`: the single record type shared by Rest's `Fact::LifecyclePhase`
//!   collector and any consumer of `Generated/Fact/lifecyclePhase.json`: `Name`
//!   (the enum member name, e.g. `Starting`), `Value` (the numeric enum value)
//!   and `Origin` (`<file>#LifecyclePhase.<Name>`, the declaring lifecycle
//!   source plus the enum member identity).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `LifecyclePhase` member by its stable name.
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

	/// The upstream origin: `vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`.
	pub Origin: String,
}
