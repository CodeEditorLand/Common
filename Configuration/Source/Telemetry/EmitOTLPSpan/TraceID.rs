//! # Telemetry::EmitOTLPSpan::TraceID: the process-wide trace ID
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: returns the process-wide 128-bit trace ID as 32
//!   lowercase hex digits, generated once per process and cached (mechanism:
//!   `OnceLock::get_or_init`).
//! - `MUST` return a nonzero value: the generator loops until `rand::random`
//!   yields a nonzero `u128` (mechanism: the `loop` with `if Value != 0`).
//!
//! ## Limits
//!
//! - One trace ID per process: every span shares it.
//! - Randomness comes from `rand::random`; this file does not specify the
//!   generator or its cryptographic strength.
//!
//! Implementation detail: `Static` caches the process trace ID used by `Fn`
//! alone.

use std::sync::OnceLock;

/// One-slot cache of the process trace ID, filled on the first `Fn` call.
static Static:OnceLock<String> = OnceLock::new();

/// Returns the process trace ID, generating it on the first call.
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

/// Proves the trace ID is 32 hex digits, nonzero, stable across calls and
/// carries no all-zero prefix.
#[cfg(test)]
mod Test {
	use super::Fn;

	/// The value is 32 ASCII hex digits with at least one nonzero digit.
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

	/// The first 16 hex digits are not all zero: the value is a full 128-bit
	/// identifier, not a narrower one zero-padded to 32 digits.
	#[test]
	fn DoesNotCarryAZeroPrefix() {
		assert!(!Fn().starts_with("0000000000000000"));
	}
}
