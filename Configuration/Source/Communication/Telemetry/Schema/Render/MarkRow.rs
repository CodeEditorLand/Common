//! # Telemetry::Schema::Render::MarkRow: synthetic mark row builder for the projection packer

pub(super) fn Fn(ID: &'static str) -> Event {
	Event {
		ID,

		Variant: "",

		Kind: EventKind::Mark,

		Severity: Severity::Info,

		Privacy: Privacy::Public,

		OTelName: ID,

		OneDSName: ID,

		ErrorSuffix: false,

		Properties: &[],
	}
}

use super::super::Row::Event::Struct as Event;
use super::super::Vocabulary::EventKind::Enum as EventKind;
use super::super::Vocabulary::Privacy::Enum as Privacy;
use super::super::Vocabulary::Severity::Enum as Severity;
