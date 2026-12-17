//! # Transport::Strategy::Breaker: the circuit-breaker state
//!
//! ## What this is
//!
//! The circuit-breaker state enum: `Closed` (default, requests flow), `Open`
//! (requests rejected immediately) and `HalfOpen` (limited test requests).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the strategy owns transitions
//!   and the refusal of requests in the `Open` state.

/// Circuit breaker state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Enum {
	/// Circuit is closed; requests flow normally.
	#[default]
	Closed,

	/// Circuit is open; requests are rejected immediately.
	Open,

	/// Circuit is half-open; limited requests are allowed to test recovery.
	HalfOpen,
}
