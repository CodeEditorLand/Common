//! # Telemetry::EmitOTLPSpan::Span: emit one OTLP span
//!
//! ## What this is
//!
//! One raw HTTP POST of an OTLP JSON span to the collector, spawned on its own
//! thread so the caller never blocks; respects the `Allowed::OTLP::Fn()` gate
//! and the `Available::Static` circuit breaker. The JSON body is built with
//! `serde_json` and split from `Fn` so it can be tested without a collector.
//!
//! ## What it refuses
//!
//! - A guessed outcome: the exporter has no evidence about whether the
//!   operation succeeded, so the span status is `Unset`. Deriving "error" from
//!   the span name was a guess, and OTLP distinguishes `Unset` from `Ok`.
//! - Unescaped payload text: the span name, the tier and every attribute key
//!   and value pass through `Escape`, so a quote or a newline cannot break the
//!   JSON body.
//! - The wrong field names: OTLP JSON spells `traceId` and `spanId`, not
//!   `traceID` and `spanID`. A collector that validates the schema drops the
//!   identifiers otherwise.

use crate::Telemetry::{Allowed, Client};

/// Build the OTLP JSON body for one span.
///
/// Built with `serde_json` rather than `format!`: the encoder owns string
/// escaping, so a quote, a newline or a control character in a span name or an
/// attribute cannot produce an invalid body.
///
/// Split from `Fn` so the payload can be tested without a live gate or a
/// collector.
fn Payload(
	Name:&str,

	TraceIDString:&str,

	SpanID:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],

	Tier:&str,
) -> String {
	let AttributesJSON:Vec<serde_json::Value> = Attributes
		.iter()
		.map(|(Key, Value)| {
			serde_json::json!({
				"key": Key,
				"value": { "stringValue": Value },
			})
		})
		.collect();

	let ServiceName = format!("land-editor-{}", Tier);

	let Version = env!("CARGO_PKG_VERSION");

	serde_json::json!({
		"resourceSpans": [{
			"resource": {
				"attributes": [
					{ "key": "service.name", "value": { "stringValue": ServiceName } },
					{ "key": "service.version", "value": { "stringValue": Version } },
					{ "key": "land.tier", "value": { "stringValue": Tier } },
				]
			},
			"scopeSpans": [{
				"scope": {
					"name": format!("land.{}", Tier),
					"version": Version,
				},
				"spans": [{
					"attributes": AttributesJSON,
					"endTimeUnixNano": EndNano.to_string(),
					"kind": 1,
					"name": Name,
					"spanId": SpanID,
					"startTimeUnixNano": StartNano.to_string(),
					"status": { "code": 0 },
					"traceId": TraceIDString,
				}]
			}]
		}]
	})
	.to_string()
}

/// Emit one OTLP span as a raw HTTP POST to the OTLP collector.
///
/// `StartNano` / `EndNano` are wall-clock (not monotonic) nanosecond
/// timestamps - use `Now::Fn()` from the caller's start.
///
/// # Parameters
/// * `Name` - The span name (e.g., `"ipc:request"`, `"file:read"`).
/// * `StartNano` - Wall-clock start timestamp in nanoseconds.
/// * `EndNano` - Wall-clock end timestamp in nanoseconds.
/// * `Attributes` - Key-value pairs of span attributes.
pub fn Fn(Name:&str, StartNano:u64, EndNano:u64, Attributes:&[(&str, &str)]) {
	if !Allowed::OTLP::Fn() {
		return;
	}

	let TierStr =
		Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common");

	Console::Telemetry::Span_Gated(
		Name,
		TierStr,
		StartNano,
		EndNano,
		Attributes,
		None,
		true,
	);
}

#[cfg(test)]
mod Test {
	use serde_json::Value;

	use super::Payload;

	/// The one span object inside a payload built for these tests.
	fn Span(Name:&str, Attributes:&[(&str, &str)]) -> Value {
		let Body = Payload(Name, "trace", "span", 1, 2, Attributes, "common");

		let Parsed:Value = serde_json::from_str(&Body).expect("valid JSON");

		Parsed["resourceSpans"][0]["scopeSpans"][0]["spans"][0].clone()
	}

	/// OTLP JSON spells the identifiers `traceId` and `spanId`; the old body
	/// used `traceID` / `spanID` and a schema-validating collector would drop
	/// them.
	#[test]
	fn UsesTheOTLPFieldNames() {
		let Span = Span("ipc:request", &[]);

		assert_eq!(Span["traceId"], "trace");

		assert_eq!(Span["spanId"], "span");

		assert!(Span.get("traceID").is_none());

		assert!(Span.get("spanID").is_none());
	}

	/// The exporter has no outcome evidence, so the status is Unset, not Ok and
	/// not an error guessed from the name.
	#[test]
	fn StatusIsUnset() {
		let Span = Span("file:error", &[]);

		assert_eq!(Span["status"]["code"], 0);
	}

	/// A quote, a backslash and a newline in a name or an attribute must round
	/// trip through the encoder, not break the body.
	#[test]
	fn EscapesAttributesAndName() {
		let Span =
			Span("name\"with\\quotes\nline", &[("key\"x", "value\nline")]);

		assert_eq!(Span["name"], "name\"with\\quotes\nline");

		assert_eq!(Span["attributes"][0]["key"], "key\"x");

		assert_eq!(
			Span["attributes"][0]["value"]["stringValue"],
			"value\nline"
		);
	}

	/// The version in the payload is the producer's own, not a literal.
	#[test]
	fn CarriesTheProducerVersion() {
		let Body = Payload("ipc:request", "trace", "span", 1, 2, &[], "common");

		let Parsed:Value = serde_json::from_str(&Body).expect("valid JSON");

		let Attributes = &Parsed["resourceSpans"][0]["resource"]["attributes"];

		let Version = Attributes
			.as_array()
			.expect("attributes array")
			.iter()
			.find(|Entry| Entry["key"] == "service.version")
			.expect("service.version");

		assert_eq!(Version["value"]["stringValue"], env!("CARGO_PKG_VERSION"));
	}
}
