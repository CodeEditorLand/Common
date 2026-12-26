//! # Telemetry::Traceparent::Test::RoundTrip: Build output parses with a 32-hex trace ID and 16-hex span ID

/// `Build::Fn` produces a header that parses with 32-hex trace ID, 16-hex span
/// ID and the sampled flag set.
#[test]
fn Fn() {

	let Header = Build::Fn();

	let Decoded = Parse::Fn(&Header).expect("parse");

	assert_eq!(Decoded.TraceID.len(), 32);

	assert_eq!(Decoded.ParentSpanID.len(), 16);

	assert!(Decoded.Sampled);
}

use super::super::{Build, Parse};
