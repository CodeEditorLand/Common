//! # Telemetry::Schema::Row::Event: one authored telemetry event row

/// One authored telemetry event row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	pub ID: &'static str,

	pub Variant: &'static str,

	pub Kind: EventKind,

	pub Severity: Severity,

	pub Privacy: Privacy,

	pub OTelName: &'static str,

	pub OneDSName: &'static str,

	pub ErrorSuffix: bool,

	pub Properties: &'static [Property],
}

/// the closed table of first-party telemetry events
#[path = "Event/Table.rs"]
pub mod Table;

use super::{
	super::Vocabulary::{
		EventKind::Enum as EventKind,
		Privacy::Enum as Privacy,
		Severity::Enum as Severity,
	},
	Property::Struct as Property,
};
