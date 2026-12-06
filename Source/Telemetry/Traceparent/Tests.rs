//! # Telemetry::Traceparent::Tests: header round-trip and rejection
//!
//! Test identities are preserved: `RoundTrip` and `RejectsMalformed`.
//!
//! Exports: none - this module is test-only.

use super::{Build, Parse};

#[test]
fn RoundTrip() {
	let Header = Build::Fn();

	let Decoded = Parse::Fn(&Header).expect("parse");

	assert_eq!(Decoded.TraceID.len(), 32);

	assert_eq!(Decoded.ParentSpanID.len(), 16);

	assert!(Decoded.Sampled);
}

#[test]
fn RejectsMalformed() {
	assert!(Parse::Fn("").is_none());

	assert!(Parse::Fn("not-a-valid-header").is_none());

	assert!(Parse::Fn("00-tooshort-00f067aa0ba902b7-01").is_none());

	assert!(
		Parse::Fn("01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01")
			.is_none()
	);
}
