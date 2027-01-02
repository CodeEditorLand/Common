//! # Telemetry::Schema::Vocabulary::Severity: severity class of an event

// Severity class of an event.
Carrier::Define_Closed_Enum!(
	Enum,
	Labels = ["debug", "info", "warn", "error"],
	Debug,
	Info,
	Warn,
	Error
);

/// Canonical lowercase severity word shared with both projections.
#[path = "Severity/AsStr.rs"]
pub mod AsStr;
