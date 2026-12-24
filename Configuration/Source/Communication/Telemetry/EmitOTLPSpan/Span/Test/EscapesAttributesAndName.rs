//! # Telemetry::EmitOTLPSpan::Span::Test::EscapesAttributesAndName: strings round trip through the encoder

use super::Support::Row;

/// A quote, a backslash and a newline in a name or an attribute must round
/// trip through the encoder, not break the body.
#[test]
fn Fn() {
	let Span =
		Row::Fn("name\"with\\quotes\nline", &[("key\"x", "value\nline")]);

	assert_eq!(Span["name"], "name\"with\\quotes\nline");

	assert_eq!(Span["attributes"][0]["key"], "key\"x");

	assert_eq!(
		Span["attributes"][0]["value"]["stringValue"],
		"value\nline"
	);
}
