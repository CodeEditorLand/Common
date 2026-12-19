//! # Telemetry::EmitOTLPSpan::Rand: a per-span identifier
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns a nonzero random 64-bit span identifier, delegated
//!   to `Console::Telemetry::Identifier` (mechanism: that function loops until
//!   the random `u64` is nonzero).
//!
//! ## Limits
//!
//! - Uniqueness across calls is probabilistic, not checked.
//! - Does not format the identifier: callers format it (for example as 16 hex
//!   digits).

/// A random nonzero 64-bit span identifier.
pub(crate) fn Fn() -> u64 { Console::Telemetry::Identifier() }

/// Proves the identifier is never zero and repeats rarely across 64 calls.
#[cfg(test)]
mod Test {
	use super::Fn;

	/// 64 consecutive calls return a nonzero identifier.
	#[test]
	fn IsNeverZero() {
		for _ in 0..64 {
			assert_ne!(Fn(), 0);
		}
	}

	/// 64 calls produce more than 60 distinct identifiers.
	#[test]
	fn DiffersBetweenCalls() {
		let mut Seen = std::collections::HashSet::new();

		for _ in 0..64 {
			Seen.insert(Fn());
		}

		assert!(Seen.len() > 60, "identifiers repeated too often");
	}
}
