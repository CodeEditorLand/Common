//! # Telemetry::Schema::Vocabulary::Privacy: privacy class of an event or property

// Privacy class of an event or property.
Carrier::Define_Closed_Enum!(
	Enum,
	Labels = ["public", "operational", "identifier", "sensitive"],
	Public,
	Operational,
	Identifier,
	Sensitive
);

/// Canonical lowercase privacy word shared with both projections.
#[path = "Privacy/AsStr.rs"]
pub mod AsStr;
