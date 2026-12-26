//! # Telemetry::EmitOTLPSpan::Rand: a per-span identifier
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns a nonzero random 64-bit span identifier, delegated
//!   to `Console::Telemetry::Runtime::Identity::Identifier::Fn` (mechanism:
//!   that function loops until the random `u64` is nonzero).
//!
//! ## Limits
//!
//! - Uniqueness across calls is probabilistic, not checked.
//! - Does not format the identifier: callers format it (for example as 16 hex
//!   digits).

/// A random nonzero 64-bit span identifier.
pub(crate) fn Fn() -> u64 {

	Console::Telemetry::Runtime::Identity::Identifier::Fn()
}

/// Proves the identifier is never zero and repeats rarely across 64 calls.
#[cfg(test)]
mod Test;
