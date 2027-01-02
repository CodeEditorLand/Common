//! # Telemetry::Capture::Event: emit a named OTLP span
//!
//! ## Contract
//!
//! - `Try_Fn(EventName, Properties)`: validates `EventName` and `Properties`
//!   against `Telemetry::Schema` and emits the event as an OTLP span through
//!   `EmitOTLPSpan::Span::Fn`; an unknown event, unknown property, missing
//!   required property or mistyped value is refused with `Err(Refusal)` and
//!   nothing is emitted.
//! - `Typed(Event, Properties)`: emits one generated
//!   `Common::Generated::TelemetrySchema::Event` row after validating its
//!   properties; dynamic `{command}` rows use `Try_Fn` with the generated name
//!   helper.
//! - `MUST NOT` emit when `Allowed::OTLP::Fn()` is `false` (mechanism:
//!   `EmitOTLPSpan::Span::Fn` early return).
//! - There is no unvalidated string emit entry: callers either pass a generated
//!   `Event` row through `Typed` or a schema name through `Try_Fn`, which
//!   returns the refusal instead of bypassing validation.
//!
//! ## Limits
//!
//! - `Properties` values are strings only.
//! - Fire-and-forget: no delivery guarantee and no result returned.
//! - A zero-duration span is emitted (start and end read back-to-back).

/// Validates and emits one named event; refuses unknown events and properties.
pub fn Try_Fn(
	EventName: &str,

	Properties: Option<Vec<(&str, &str)>>,
) -> Result<(), crate::Telemetry::Schema::Vocabulary::Refusal::Enum> {
	let Provided: Vec<(&str, &str)> = Properties.unwrap_or_default();

	crate::Telemetry::Schema::Validate::Event::Fn(EventName, &Provided)?;

	Emit(EventName, &Provided);

	Ok(())
}

/// Validates and emits one generated static event row.
pub fn Typed(
	Event: crate::Generated::TelemetrySchema::Event,

	Properties: Option<Vec<(&str, &str)>>,
) {
	let Provided: Vec<(&str, &str)> = Properties.unwrap_or_default();

	if Event.Validate_Properties(&Provided).is_err() {
		return;
	}

	let Name = Event.ID();

	if Name.contains('{') {
		return;
	}

	Emit(Name, &Provided);
}

fn Emit(EventName: &str, Properties: &[(&str, &str)]) {
	EmitOTLPSpan::Span::Fn(
		EventName,
		EmitOTLPSpan::Now::Fn(),
		EmitOTLPSpan::Now::Fn(),
		Properties,
	);
}

use crate::Telemetry::EmitOTLPSpan;
