//! # Telemetry::Schema::Construct::Point: point event row constructor

/// Build one point-kind event row with its wire id, severity, privacy and
/// properties.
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

use super::super::{
	Row::{Event::Struct as Event, Property::Struct as Property},
	Vocabulary::{
		EventKind::Enum as EventKind,
		Privacy::Enum as Privacy,
		Severity::Enum as Severity,
	},
};
