//! # Transport::Strategy::Metrics::Test: breaker state and reset
//!
//! ## Contract
//!
//! - Proves a new metrics container reports `Closed`,
//!   `SetCircuitBreakerState` round-trips, and `Reset` restores the default
//!   state.
//!
//! ## Limits
//!
//! - Test-only; it does not exercise latency or counter arithmetic.

mod DefaultsToClosed;
mod StateIsTyped;
mod ResetClearsTheState;
