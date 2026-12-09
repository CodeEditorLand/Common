//! # Telemetry::EmitOTLPSpan::Rand: a per-span identifier
//!
//! A random 64-bit value, never zero.
//!
//! ## Why random
//!
//! The previous value hashed the thread id and the clock. That is deterministic
//! given those inputs, so two processes started at the same nanosecond on the
//! same thread could mint the same span id, and a caller could predict the next
//! one. A span id only needs to be unique, not secret, but random is both
//! cheaper to reason about and already available: `rand` is a declared
//! dependency.
//!
//! Exports: `Fn` (crate-visible).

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
mod Tests {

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
