//! # Transport::CircuitBreaker: fault tolerance for one transport
//!
//! ## Contract
//!
//! - `Struct::New(Configuration)`, `IsClosed()`, `RecordSuccess()` and
//!   `RecordFailure()` track consecutive failures for one transport.
//! - `MUST` open the circuit once `FailureCount >=
//!   Configuration.FailureThreshold` (mechanism: comparison in
//!   `RecordFailure`).
//! - `MUST` reset `FailureCount` to `0` and close on `RecordSuccess`.
//! - Refuses requests while open: `IsClosed` returns `false` once `IsOpen` is
//!   set; the transport layer decides what to do with that state.
//!
//! ## Limits
//!
//! - Does not consult `ResetTimeout` or `SuccessThreshold`: the breaker has no
//!   half-open state or timed reset yet.
//! - Does not execute requests or decide retries; it only records outcomes.

/// A circuit breaker wrapping one transport.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Breaker thresholds.
	Configuration:Configuration::Struct,

	/// Consecutive failures since the last recorded success.
	FailureCount:u32,

	/// Whether the circuit is currently open.
	IsOpen:bool,
}

pub mod Configuration {
	//! # Transport::CircuitBreaker::Configuration: breaker thresholds
	//!
	//! ## Contract
	//!
	//! - `Struct` holds `FailureThreshold` (default `5`), `ResetTimeout`
	//!   (default 60 s) and `SuccessThreshold` (default `2`).
	//! - `From<&Transport::Config::Struct>` projects `FailureThreshold` and
	//!   `ResetTimeout` from the shared configuration and keeps
	//!   `SuccessThreshold` at its default (mechanism: `From` impl).
	//!
	//! ## Limits
	//!
	//! - The breaker enforces only `FailureThreshold`; `ResetTimeout` and
	//!   `SuccessThreshold` are carried but not consulted by the breaker's
	//!   current state machine.

	use std::time::Duration;

	/// Configuration for the circuit breaker.
	#[derive(Debug, Clone)]
	pub struct Struct {
		/// Number of consecutive failures before the circuit opens.
		pub FailureThreshold:u32,

		/// Duration to wait before transitioning to half-open (not consulted
		/// by the breaker's current state machine).
		pub ResetTimeout:Duration,

		/// Successful requests in half-open state required to close the
		/// circuit (not consulted by the breaker's current state machine).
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

		/// The view projects the shared threshold and reset timeout and keeps
		/// the default success threshold.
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

		/// The projected defaults equal `Struct::default` for threshold and
		/// reset timeout.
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
