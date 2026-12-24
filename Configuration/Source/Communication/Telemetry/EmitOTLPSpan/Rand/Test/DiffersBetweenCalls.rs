//! # Telemetry::EmitOTLPSpan::Rand::Test::DiffersBetweenCalls: 64 calls produce more than 60 distinct identifiers

use super::super::Fn;

/// 64 calls produce more than 60 distinct identifiers.
#[test]
fn Fn() {
	let mut Seen = std::collections::HashSet::new();

	for _ in 0..64 {
		Seen.insert(Fn());
	}

	assert!(Seen.len() > 60, "identifiers repeated too often");
}
