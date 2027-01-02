//! # Telemetry::Schema::Validate::Event: validate one event id and its property set against the schema

/// Validate an event id and its property set against the schema.
pub fn Fn(
	ID: &str,

	Properties: &[(&str, &str)],
) -> Result<(), Refusal> {
	if let Some(Row) = Lookup::Event::Fn(ID) {
		return super::Properties::Fn(Row.Properties, Properties);
	}

	if let Some(Mark) = Lookup::Mark::Fn(ID) {
		return super::Properties::Fn(
			super::super::Mark::Properties::Fn(Mark),
			Properties,
		);
	}

	Err(Refusal::UnknownEvent)
}

use super::super::Lookup;
use super::super::Vocabulary::Refusal::Enum as Refusal;
