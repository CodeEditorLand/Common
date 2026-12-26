//! # Telemetry::EmitOTLPSpan::Rand::Test::IsNeverZero: 64 consecutive calls return a nonzero identifier

/// 64 consecutive calls return a nonzero identifier.
#[test]
fn Fn() {

	for _ in 0..64 {
		assert_ne!(super::super::Fn(), 0);
	}
}
