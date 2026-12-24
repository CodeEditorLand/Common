//! # Telemetry::Traceparent::TraceID::Test::IsA128BitIdentifier: the value is 32 characters long

use super::super::Fn;

/// The value is 32 characters long.
#[test]
fn Fn() {
	assert_eq!(Fn().len(), 32);
}
