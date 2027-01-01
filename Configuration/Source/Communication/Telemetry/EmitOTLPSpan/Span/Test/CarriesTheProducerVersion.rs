//! # Telemetry::EmitOTLPSpan::Span::Test::CarriesTheProducerVersion: the version in the payload is the producer's own

/// The version in the payload is the producer's own, not a literal.
#[test]
fn Fn() {

	let Body = super::super::Payload::Fn(
		"ipc:request",

		"trace",

		"span",

		1,

		2,

		&[],

		"common",
	);

	let Parsed:Value = serde_json::from_str(&Body).expect("valid JSON");

	assert_eq!(
		(&Parsed["resourceSpans"][0]["resource"]["attributes"])
			.as_array()
			.expect("attributes array")
			.iter()
			.find(|Entry| Entry["key"] == "service.version")
			.expect("service.version")["value"]["stringValue"],

		crate::Generated::BuildInfo::Version
	);
}

use serde_json::Value;
