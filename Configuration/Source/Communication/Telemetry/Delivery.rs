//! # Telemetry::Delivery: consent-gated off-device telemetry delivery
//!
//! ## Contract
//!
//! - `Event(Kind, Name, Properties, Consent) -> bool`: delivers one point
//!   event as an OTLP span through the shared `EmitOTLPSpan::Send` delegate;
//!   an error-kind event carries the `telemetry-error` status attribute.
//! - `Metric(Kind, Name, Count, Sum, Properties, Consent) -> bool`: delivers
//!   one OTLP sum data point through `Console::Telemetry::Emit::Metrics`.
//! - `Properties(Data) -> Vec<(String, String)>`: flattens a JSON telemetry
//!   data object into string OTLP attributes; a string value stays verbatim and
//!   any other value is serialised as JSON text, so a non-object yields no
//!   attributes.
//! - `MUST NOT` deliver when `Consent::Allows(Kind)` is `false` or
//!   `Allowed::Delivery::Fn()` is `false` (mechanism: early `false`).
//! - `MUST NOT` deliver an empty event name (mechanism: early `false`).
//! - Returns whether the delivery was attempted; the transport is
//!   fire-and-forget and reports no delivery result.
//!
//! ## Limits
//!
//! - Span attributes are string-valued only; callers stringify typed values.
//! - Metrics do not consult the `EmitOTLPSpan::Available` circuit breaker; the
//!   Console pipe owns the raw POST outcomes.
//! - Named events from stock VS Code are not validated against the closed
//!   first-party `Telemetry::Schema`; that schema owns Land's own telemetry
//!   rows only.
//!
//! Because: every telemetry channel (IPC appender, custom endpoint, RPC
//! service) funnels through one consent-gated sender instead of each
//! forwarding only to a local log.

/// Delivers one consent-gated telemetry event; returns whether it was attempted.
pub fn Event(
	Kind:super::Consent::TelemetryKindEnum,

	Name:&str,

	Properties:&[(&str, &str)],

	Consent:&super::Consent::TelemetryConsentRow,
) -> bool {
	if Name.is_empty() || !super::Allowed::Delivery::Fn() || !Consent.Allows(Kind) {
		return false;
	}

	let Error = match Kind {
		super::Consent::TelemetryKindEnum::Error => Some("telemetry-error"),

		_ => None,
	};

	let Start = super::EmitOTLPSpan::Now::Fn();

	let End = super::EmitOTLPSpan::Now::Fn();

	super::EmitOTLPSpan::Send::Fn(Name, Start, End, Properties, Error);

	true
}

/// Flattens a JSON telemetry data object into string OTLP attributes.
///
/// A string value stays verbatim; any other value is serialised as JSON text.
/// A non-object yields no attributes.
pub fn Properties(Data:&serde_json::Value) -> Vec<(String, String)> {
	let mut Owned:Vec<(String, String)> = Vec::new();

	if let serde_json::Value::Object(Map) = Data {
		for (Key, Each) in Map {
			let Value = match Each {
				serde_json::Value::String(Text) => Text.clone(),

				Other => Other.to_string(),
			};

			Owned.push((Key.clone(), Value));
		}
	}

	Owned
}

/// Delivers one consent-gated metric data point; returns whether it was attempted.
pub fn Metric(
	Kind:super::Consent::TelemetryKindEnum,

	Name:&str,

	Count:u64,

	Sum:f64,

	Properties:&[(&str, &str)],

	Consent:&super::Consent::TelemetryConsentRow,
) -> bool {
	if Name.is_empty() || !super::Allowed::Delivery::Fn() || !Consent.Allows(Kind) {
		return false;
	}

	Console::Telemetry::Emit::Metrics::Metric_Gated::Fn(
		Name,

		super::Client::TierStatic
			.get()
			.map(|Tier| Tier.AsStr())
			.unwrap_or("common"),

		Count,

		Sum,

		Properties,

		true,
	);

	true
}

#[cfg(test)]
mod Test {
	use super::{Event, Metric, Properties};

	use crate::Telemetry::Consent::{TelemetryConsentRow, TelemetryKindEnum};

	#[test]
	fn Refuses_Without_Consent() {
		assert!(!Event(
			TelemetryKindEnum::Usage,
			"usage-event",
			&[],
			&TelemetryConsentRow::Off()
		));

		assert!(!Metric(
			TelemetryKindEnum::Usage,
			"usage-metric",
			1,
			1.0,
			&[],
			&TelemetryConsentRow::Off()
		));
	}

	#[test]
	fn Refuses_An_Empty_Name() {
		let Consent = TelemetryConsentRow::From_Projection(3, true);

		assert!(!Event(TelemetryKindEnum::Usage, "", &[], &Consent));

		assert!(!Metric(TelemetryKindEnum::Usage, "", 1, 1.0, &[], &Consent));
	}

	#[test]
	fn Properties_Flattens_Object_Values() {
		let Owned = Properties(&serde_json::json!({
			"text": "a",
			"count": 2,
			"flag": true,
		}));

		assert!(Owned.contains(&("text".to_string(), "a".to_string())));

		assert!(Owned.contains(&("count".to_string(), "2".to_string())));

		assert!(Owned.contains(&("flag".to_string(), "true".to_string())));

		assert!(Properties(&serde_json::json!([1, 2])).is_empty());
	}
}
