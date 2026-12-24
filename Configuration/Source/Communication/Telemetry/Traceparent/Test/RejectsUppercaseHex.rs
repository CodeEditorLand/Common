//! # Telemetry::Traceparent::Test::RejectsUppercaseHex: uppercase hex is a malformed header

/// The specification requires lowercase hex; uppercase is a malformed header,
/// not an equivalent spelling.
#[test]
fn Fn() {
	assert!(
		Parse::Fn(&format!("00-{}-{Span}-01", Trace.to_uppercase())).is_none()
	);

	assert!(
		Parse::Fn(&format!("00-{Trace}-{}-01", Span.to_uppercase())).is_none()
	);
}

use super::super::Parse;
use super::Span::Const as Span;
use super::Trace::Const as Trace;
