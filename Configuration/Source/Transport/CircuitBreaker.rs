//! # Transport::CircuitBreaker: fault tolerance for one transport
//!
//! ## What this is
//!
//! A circuit breaker wrapping one transport: tracks consecutive failures,
//! opens when the configured `FailureThreshold` is reached, and closes again
//! on a recorded success.
//!
//! ## What it refuses
//!
//! - Requests while open: `IsClosed` returns false once the circuit has opened;
//!   the transport layer decides what to do with that state.

/// A circuit breaker wrapping one transport.
#[derive(Debug, Clone)]
pub struct Struct {
	Configuration:Configuration::Struct,

	FailureCount:u32,

	IsOpen:bool,
}

pub mod Configuration {

	//! # Transport::CircuitBreaker::Configuration: breaker thresholds
	//!
	//! ## What this is
	//!
	//! The breaker thresholds: consecutive failures before opening (default 5),
	//! reset timeout (default 60 s) and half-open successes to close (default
	//! 2), projected from the shared `Transport::Config` via `From`.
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

		/// Successful requests in half-open state required to close the
		/// circuit.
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
	/// `Transport::Config` owns the failure threshold and reset timeout; this
	/// type is the breaker's view of them. `SuccessThreshold` has no shared
	/// field, so it keeps its own default.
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
}

impl Struct {
	/// Creates a new circuit breaker with the given configuration.
	pub fn New(Configuration:Configuration::Struct) -> Self {
		Self { Configuration, FailureCount:0, IsOpen:false }
	}

	/// Returns `true` if the circuit allows requests through.
	pub fn IsClosed(&self) -> bool { !self.IsOpen }

	/// Records a successful request, resetting the failure counter.
	pub fn RecordSuccess(&mut self) {
		self.FailureCount = 0;

		self.IsOpen = false;
	}

	/// Records a failed request, potentially opening the circuit.
	pub fn RecordFailure(&mut self) {
		self.FailureCount += 1;

		if self.FailureCount >= self.Configuration.FailureThreshold {
			self.IsOpen = true;
		}
	}
}
