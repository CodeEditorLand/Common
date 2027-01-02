//! # Telemetry::Schema::Vocabulary::EventKind: kind of emitted telemetry record

// Kind of emitted telemetry record.
Carrier::Define_Closed_Enum!(
	Enum,
	Labels = ["span", "event", "mark"],
	Span,
	Event,
	Mark
);

/// Canonical lowercase event kind word shared with both projections.
#[path = "EventKind/AsStr.rs"]
pub mod AsStr;
