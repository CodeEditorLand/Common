//! # Telemetry::EmitOTLPSpan::Span::Test::Support::Row: the one span object inside a payload built for these tests

/// The one span object inside a payload built for these tests.
pub(crate) fn Fn(Name:&str, Attributes:&[(&str, &str)]) -> Value {
	let Body = super::super::super::Payload::Fn(
		Name,
		"trace",
		"span",
		1,
		2,
		Attributes,
		"common",
	);

	let Eliminated:Value = serde_json::from_str(&Body).expect("valid JSON");

	Eliminated["resourceSpans"][0]["scopeSpans"][0]["spans"][0].clone()
}

use serde_json::Value;
