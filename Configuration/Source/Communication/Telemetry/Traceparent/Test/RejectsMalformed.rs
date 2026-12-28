//! # Telemetry::Traceparent::Test::RejectsMalformed: empty, non-numeric, short and version-01 headers are rejected

/// Empty, non-numeric, short and version-`01` headers are rejected.
#[test]
fn Fn() {

	assert!(Parse::Fn("").is_none());

	assert!(Parse::Fn("not-a-valid-header").is_none());

	assert!(Parse::Fn("00-tooshort-00f067aa0ba902b7-01").is_none());

	assert!(
		Parse::Fn("01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01")
			.is_none()
	);
}

use super::super::Parse;
