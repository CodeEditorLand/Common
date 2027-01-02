//! # Transport::Policy::Row::EnvelopeField: one envelope field row

/// One envelope field row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The carrier whose envelope declares the field.
	pub TransportCarrier: TransportCarrier::Enum,

	/// The semantic role of the field.
	pub Role: FieldRole::Enum,

	/// The wire field name.
	pub Field: &'static str,

	/// The wire value type.
	pub Type: &'static str,

	/// Whether the field may be absent.
	pub Optional: bool,
}

/// Every envelope field row.
#[path = "EnvelopeField/Table.rs"]
pub mod Table;

use super::super::Vocabulary::{FieldRole, TransportCarrier};
