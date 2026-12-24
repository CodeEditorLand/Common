//! # Telemetry::EmitOTLPSpan::TraceID::Test::DoesNotCarryAZeroPrefix: the first 16 hex digits are not all zero

use super::super::Fn;

/// The first 16 hex digits are not all zero: the value is a full 128-bit
/// identifier, not a narrower one zero-padded to 32 digits.
#[test]
fn Fn() {
	assert!(!Fn().starts_with("0000000000000000"));
}
