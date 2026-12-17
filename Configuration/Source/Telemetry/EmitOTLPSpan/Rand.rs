//! # Telemetry::EmitOTLPSpan::Rand: a per-span identifier
//!
//! ## What this is
//!
//! A random nonzero 64-bit span identifier minted with `rand` (the earlier
//! implementation hashed thread id and clock, which could collide and was
//! predictable).
//!
//! ## What it refuses
//!
//! - Zero: the loop retries until the random value is nonzero; tests assert
//!   non-zero and that identifiers differ between calls.

/// A random nonzero 64-bit span identifier.
pub(crate) fn Fn() -> u64 {
	loop {
		let Value:u64 = rand::random();

		if Value != 0 {
			return Value;
		}
	}
}

#[cfg(test)]
mod Test {

	use super::Fn;

	#[test]
	fn IsNeverZero() {
		for _ in 0..64 {
			assert_ne!(Fn(), 0);
		}
	}

	#[test]
	fn DiffersBetweenCalls() {
		let mut Seen = std::collections::HashSet::new();

		for _ in 0..64 {
			Seen.insert(Fn());
		}

		assert!(Seen.len() > 60, "identifiers repeated too often");
	}
}
