//! # Telemetry::Schema::Construct::Point: point event row constructor

/// Build one point-kind event row with its wire id, severity, privacy and properties.
pub const fn Fn(
	ID: &'static str,

	Variant: &'static str,

	Severity: Severity,

	Privacy: Privacy,

	Properties: &'static [Property],
) -> Event {
	Event {
		ID,

		Variant,

		Kind: EventKind::Event,

		Severity,

		Privacy,

		OTelName: ID,

		OneDSName: ID,

		ErrorSuffix: false,

		Properties,
	}
}

use super::super::Row::Event::Struct as Event;
use super::super::Row::Property::Struct as Property;
use super::super::Vocabulary::EventKind::Enum as EventKind;
use super::super::Vocabulary::Privacy::Enum as Privacy;
use super::super::Vocabulary::Severity::Enum as Severity;
