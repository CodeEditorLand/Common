//! # Telemetry::Traceparent::TraceID::Test::AgreesWithTheExporter: the value equals EmitOTLPSpan::TraceID::Fn

/// The value equals `EmitOTLPSpan::TraceID::Fn`.
#[test]
fn Fn() {

	assert_eq!(
		super::super::Fn(),

		crate::Telemetry::EmitOTLPSpan::TraceID::Fn()
	);
}
