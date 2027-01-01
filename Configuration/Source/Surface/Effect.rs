//! # Surface::Effect: typed effect rows
//!
//! ## Contract
//!
//! - `Row` is the canonical Effect body row (`Notice<EffectKind<Action,
//!   Result>>` body; `crate::Notice::Effect<Action, Result>`).
//! - Action/result type labels, owner, provenance and weight are typed slots.
//!
//! ## Limits
//!
//! - Declaration row only; effect execution stays with the owning Elements.

/// One typed effect row (action/result pair carried by the effect kind).
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Stable effect address.
	pub ID: String,

	/// Action type label.
	pub Action: String,

	/// Result type label.
	pub Result: String,

	/// Owning plane/owner.
	pub Owner: String,

	/// Provenance label.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// Canonical effect row alias.
pub type EffectRow = Row;
