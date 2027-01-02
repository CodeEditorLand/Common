//! # Telemetry::Schema::Vocabulary::PropertyType: declared value type of a property

// Declared value type of a property.
Carrier::Define_Closed_Enum!(
	Enum,
	Labels = ["string", "integer", "boolean"],
	String,
	Integer,
	Boolean
);

/// Canonical lowercase property type word shared with both projections.
#[path = "PropertyType/AsStr.rs"]
pub mod AsStr;
