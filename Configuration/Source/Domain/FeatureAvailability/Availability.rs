//! # FeatureAvailability::Availability: the canonical typed availability state
//!
//! ## Contract
//!
//! - The enum has exactly the nine canonical states shared with Maintain's
//!   `FeatureCore::Model::Availability`: `Native`, `Reactor`, `Legacy`,
//!   `Echo`, `UpstreamShim`, `Extension`, `Cocoon`, `Unavailable`, `Degraded`.
//! - `Key()` returns the canonical spelling used in generated tables, JSON
//!   artifacts and diagnostics; `Parse` accepts exactly those spellings and
//!   returns `None` for anything else.
//! - `Is_Degraded` / `Is_Reactor` / `Is_Fallback` are pure predicates over the
//!   state.
//!
//! ## Limits
//!
//! - No serialization framework dependency: callers render `Key()` into JSON
//!   or generated Rust string tables.

/// Runtime availability state for one feature or capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Availability {
	/// Rust-native implementation active.
	Native,

	/// A reactor slice is active.
	Reactor,

	/// The non-reactor legacy path is active.
	Legacy,

	/// The echo/transport sidecar path is active.
	Echo,

	/// The default: upstream VS Code TypeScript shim.
	UpstreamShim,

	/// Extension-contributed implementation active.
	Extension,

	/// Cocoon extension-host implementation active.
	Cocoon,

	/// Not compiled or not available for this profile/flavor.
	Unavailable,

	/// Available with a documented fallback/degradation.
	Degraded,
}

impl Availability {
	/// Every state in canonical declaration order.
	pub const ALL:&'static [Availability] = &[
		Availability::Native,
		Availability::Reactor,
		Availability::Legacy,
		Availability::Echo,
		Availability::UpstreamShim,
		Availability::Extension,
		Availability::Cocoon,
		Availability::Unavailable,
		Availability::Degraded,
	];

	/// Stable key used in generated tables, JSON artifacts and diagnostics.
	pub fn Key(&self) -> &'static str {
		match self {
			Availability::Native => "Native",

			Availability::Reactor => "Reactor",

			Availability::Legacy => "Legacy",

			Availability::Echo => "Echo",

			Availability::UpstreamShim => "UpstreamShim",

			Availability::Extension => "Extension",

			Availability::Cocoon => "Cocoon",

			Availability::Unavailable => "Unavailable",

			Availability::Degraded => "Degraded",
		}
	}

	/// Parses a canonical key; an unknown key returns `None`.
	pub fn Parse(Value:&str) -> Option<Availability> {
		Availability::ALL
			.iter()
			.copied()
			.find(|Each| Each.Key() == Value)
	}

	/// Whether this state is an explicit degraded fallback.
	pub fn Is_Degraded(&self) -> bool { matches!(self, Availability::Degraded) }

	/// Whether this state is the reactor slice.
	pub fn Is_Reactor(&self) -> bool { matches!(self, Availability::Reactor) }

	/// Whether this state names a non-primary (fallback, degraded or
	/// unavailable) path rather than the primary implementation.
	pub fn Is_Fallback(&self) -> bool {
		matches!(
			self,
			Availability::Legacy
				| Availability::Echo
				| Availability::Unavailable
				| Availability::Degraded
		)
	}
}

impl std::fmt::Display for Availability {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.Key())
	}
}
