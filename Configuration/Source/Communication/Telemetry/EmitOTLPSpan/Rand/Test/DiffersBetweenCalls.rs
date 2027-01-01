//! # Telemetry::EmitOTLPSpan::Rand::Test::DiffersBetweenCalls: 64 calls produce more than 60 distinct identifiers

/// 64 calls produce more than 60 distinct identifiers.
#[test]
fn Fn() {

	let mut Seen = BBTreeSet::new();

	for _ in 0..64 {
		Seen.insert(super::super::Fn());
	}

	assert!(Seen.len() > 60, "identifiers repeated too often");
}

use bbtree::unsync::BBTreeSet;
