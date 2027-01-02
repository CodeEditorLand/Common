//! # Telemetry::Schema::Vocabulary::Refusal: why an event or property set was refused

// Why an event or property set was refused.
Carrier::Define_Closed_Enum!(
	Enum,
	Labels = [
		"unknown-event",
		"unknown-property",
		"missing-property",
		"invalid-property-value"
	],
	UnknownEvent,
	UnknownProperty,
	MissingProperty,
	InvalidPropertyValue
);

/// Canonical lowercase refusal word shared with both projections.
#[path = "Refusal/AsStr.rs"]
pub mod AsStr;
