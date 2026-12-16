//! # Telemetry::EmitOTLPSpan::TraceID: the process-wide trace ID
//!
//! Generated once and cached, so every span emitted by this process shares one
//! trace ID.
//!
//! ## Why 128 random bits
//!
//! The previous value was `format!("{:032x}", DefaultHasher::finish() as
//! u128)`. `DefaultHasher` produces 64 bits, so the top 16 hex digits were
//! always zero and the identifier carried half the width it claimed. A W3C
//! trace ID is 128 bits and must not be all zero; this produces 128 random bits
//! and refuses zero.
//!
//! A process-wide trace ID is not a request trace. Request-scoped context is a
//! separate change; this keeps the current process-scoped contract while
//! making the value well formed.
//!
//! Exports: `Fn` (crate-visible).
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
mod Tests {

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
