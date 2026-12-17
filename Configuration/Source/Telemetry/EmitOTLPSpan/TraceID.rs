//! # Telemetry::EmitOTLPSpan::TraceID: the process-wide trace ID
//!
//! ## What this is
//!
//! The process-wide 128-bit trace ID, generated once with `rand` and cached in
//! a `OnceLock`, so every span emitted by this process shares one trace ID
//! (the earlier value formatted a 64-bit hash as 128 bits, leaving sixteen
//! zero prefix digits).
//!
//! ## What it refuses
//!
//! - Zero: the generator loops until the random `u128` is nonzero; tests assert
//!   32 hex digits, no zero prefix and stability across calls.
//!
//! Implementation detail: `Static` caches the process trace ID used by `Fn`
//! alone.

use std::sync::OnceLock;

static Static:OnceLock<String> = OnceLock::new();

pub(crate) fn Fn() -> &'static str {
	Static.get_or_init(|| {
		loop {
			let Value:u128 = rand::random();

			if Value != 0 {
				return format!("{:032x}", Value);
			}
		}
	})
}

#[cfg(test)]
mod Test {

	use super::Fn;

	#[test]
	fn IsA128BitIdentifier() {
		let Value = Fn();

		assert_eq!(Value.len(), 32);

		assert!(Value.chars().all(|Character| Character.is_ascii_hexdigit()));

		assert!(Value.chars().any(|Character| Character != '0'));
	}

	/// The ID is process-scoped by design: every call returns the same value.
	#[test]
	fn IsStableAcrossCalls() {
		assert_eq!(Fn(), Fn());
	}

	/// The old value always began with sixteen zeros because it formatted a
	/// 64-bit hash as 128 bits.
	#[test]
	fn DoesNotCarryAZeroPrefix() {
		assert!(!Fn().starts_with("0000000000000000"));
	}
}
