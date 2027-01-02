//! # Telemetry::Schema::Row::Property: one typed property of an event

/// One typed property of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Key: &'static str,

	pub Type: PropertyType,

	pub Required: bool,

	pub Privacy: Privacy,

	pub OTelAttribute: &'static str,

	pub OneDSKey: &'static str,
}

use super::super::Vocabulary::Privacy::Enum as Privacy;
use super::super::Vocabulary::PropertyType::Enum as PropertyType;
