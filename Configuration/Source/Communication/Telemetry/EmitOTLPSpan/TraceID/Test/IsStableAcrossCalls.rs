//! # Telemetry::EmitOTLPSpan::TraceID::Test::IsStableAcrossCalls: every call returns the same value

use super::super::Fn;

/// The ID is process-scoped by design: every call returns the same value.
#[test]
fn Fn() {
	assert_eq!(Fn(), Fn());
}
