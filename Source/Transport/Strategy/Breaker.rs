//! # Transport::Strategy::Breaker: the circuit-breaker state
//!
//! Exports: `Enum`.

/// Circuit breaker state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Circuit is closed; requests flow normally.
	Closed,

	/// Circuit is open; requests are rejected immediately.
	Open,

	/// Circuit is half-open; limited requests are allowed to test recovery.
	HalfOpen,
}
