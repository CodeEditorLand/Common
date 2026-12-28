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
//! Implementation detail: `Static::Static` caches the process trace ID used by
//! `Fn` alone.

/// One-slot cache of the process trace ID, filled on the first `Fn` call.
mod Static;

/// Returns the process trace ID, generating it on the first call.
pub(crate) fn Fn() -> &'static str {

	Static::Static.get_or_init(|| {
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
mod Test;
