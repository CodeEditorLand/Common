//! # Telemetry::Schema::Construct::Whole: integer property row constructor

/// Build one integer-typed property row with its OTel attribute and 1DS key.
pub const fn Fn(
	Key: &'static str,

	Required: bool,

	Privacy: Privacy,

	OTelAttribute: &'static str,
) -> Property {
	Property {
		Key,

		Type: PropertyType::Integer,

		Required,

		Privacy,

		OTelAttribute,

		OneDSKey: Key,
	}
}

use super::super::Row::Property::Struct as Property;
use super::super::Vocabulary::Privacy::Enum as Privacy;
use super::super::Vocabulary::PropertyType::Enum as PropertyType;
