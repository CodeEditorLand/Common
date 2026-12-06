//! # Transport::CircuitBreaker::Configuration: breaker thresholds
//!
//! Exports: `Struct`.

use std::time::Duration;

/// Configuration for the circuit breaker.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Number of consecutive failures before the circuit opens.
	pub FailureThreshold:u32,

	/// Duration to wait before transitioning to half-open.
	pub ResetTimeout:Duration,

	/// Successful requests in half-open state required to close the circuit.
	pub SuccessThreshold:u32,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			FailureThreshold:5,

			ResetTimeout:Duration::from_secs(60),

			SuccessThreshold:2,
		}
	}
}
