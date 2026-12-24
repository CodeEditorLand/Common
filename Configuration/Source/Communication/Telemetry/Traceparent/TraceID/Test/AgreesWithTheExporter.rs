//! # Telemetry::Traceparent::TraceID::Test::AgreesWithTheExporter: the value equals EmitOTLPSpan::TraceID::Fn

use super::super::Fn;

/// The value equals `EmitOTLPSpan::TraceID::Fn`.
#[test]
fn Fn() {
	assert_eq!(Fn(), crate::Telemetry::EmitOTLPSpan::TraceID::Fn());
}
