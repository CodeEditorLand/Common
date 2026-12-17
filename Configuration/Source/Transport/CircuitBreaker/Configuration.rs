//! # Transport::CircuitBreaker::Configuration: breaker thresholds
//!
//! ## What this is
//!
//! The breaker thresholds: consecutive failures before opening (default 5),
//! reset timeout (default 60 s) and half-open successes to close (default 2),
//! projected from the shared `Transport::Config` via `From`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain config struct; the breaker owns
//!   enforcing the thresholds.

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

/// Project the shared transport configuration onto the breaker view.
///
/// `Transport::Config` owns the failure threshold and reset timeout; this type
/// is the breaker's view of them. `SuccessThreshold` has no shared field, so it
/// keeps its own default.
impl From<&super::super::Config::Struct> for Struct {
	fn from(Config:&super::super::Config::Struct) -> Self {
		Self {
			FailureThreshold:Config.CircuitBreakerFailureThreshold,

			ResetTimeout:Config.CircuitBreakerResetTimeout,

			SuccessThreshold:Self::default().SuccessThreshold,
		}
	}
}

#[cfg(test)]
mod Test {

	use std::time::Duration;

	use super::Struct;
	use crate::Transport::Config;

	#[test]
	fn ProjectsTheSharedConfiguration() {
		let Shared = Config::Struct::default()
			.WithCircuitBreakerThreshold(9)
			.WithCircuitBreakerResetTimeout(Duration::from_secs(15));

		let View = Struct::from(&Shared);

		assert_eq!(View.FailureThreshold, 9);

		assert_eq!(View.ResetTimeout, Duration::from_secs(15));

		assert_eq!(View.SuccessThreshold, 2);
	}

	#[test]
	fn DefaultsAgreeWithTheSharedDefaults() {
		let View = Struct::from(&Config::Struct::default());

		let Fallback = Struct::default();

		assert_eq!(View.FailureThreshold, Fallback.FailureThreshold);

		assert_eq!(View.ResetTimeout, Fallback.ResetTimeout);
	}
}
