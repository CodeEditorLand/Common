//! # Telemetry::EmitOTLPSpan::TraceID::Test::IsStableAcrossCalls: every call returns the same value

/// The ID is process-scoped by design: every call returns the same value.
#[test]
fn Fn() {

	assert_eq!(super::super::Fn(), super::super::Fn());
}
