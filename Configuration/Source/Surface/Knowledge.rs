//! # Surface::Knowledge: typed knowledge-catalog rows
//!
//! ## Contract
//!
//! - `Row` is the canonical Knowledge body row (`Notice<KnowledgeKind>` and
//!   `Notice<CompositionKind>` body; `crate::Notice::Knowledge` /
//!   `crate::Notice::Composition`).
//! - Storage stays with Store::Derived/redb/Hosted owners; this row is the
//!   typed metadata/measurement of one Knowledge shard.
//!
//! ## Limits
//!
//! - Declaration row only.

/// One typed knowledge-catalog row: metadata/measurement of one Knowledge
/// shard.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Stable knowledge identity.
	pub ID: String,

	/// Schema name the shard holds.
	pub Schema_Name: String,

	/// Schema/version label.
	pub Version: String,

	/// Build profile label.
	pub Profile: String,

	/// Shard label.
	pub Shard: String,

	/// Provenance label.
	pub Provenance: String,

	/// Measurement label/summary.
	pub Measurement: String,

	/// Number of known instances in the shard.
	pub Instances_Count: u32,

	/// Coverage label.
	pub Coverage: String,

	/// Portable weight.
	pub Weight: u32,
}

/// Canonical knowledge row alias.
pub type KnowledgeRow = Row;
