//! # Transport::CircuitBreaker: fault tolerance for one transport
//!
//! ## Contract
//!
//! - `Struct::New(Configuration)`, `IsClosed()`, `RecordSuccess()` and
//!   `RecordFailure()` track consecutive failures for one transport.
//! - `MUST` open the circuit once `FailureCount >=
//!   Configuration.FailureThreshold` (mechanism: comparison in
//!   `RecordFailure`); opening records the time in `OpenedAt`.
//! - `MUST` reset `FailureCount` to `0` and close on `RecordSuccess`; while
//!   half-open a success counts toward `SuccessThreshold` and the circuit
//!   closes once that many probes succeed.
//! - `IsClosed` returns `true` for an open circuit once `ResetTimeout` has
//!   elapsed since `OpenedAt` (half-open: probes are allowed); a failure in
//!   half-open reopens the circuit and restarts `ResetTimeout`.
//! - Refuses requests while open: `IsClosed` returns `false` once `IsOpen` is
//!   set and `ResetTimeout` has not elapsed; the transport layer decides what
//!   to do with that state.
//!
//! ## Limits
//!
//! - Does not execute requests or decide retries; it only records outcomes.
//! - The half-open check uses `Instant::elapsed` at call time; there is no
//!   background timer.

/// A circuit breaker wrapping one transport.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Breaker thresholds.
	Configuration:Configuration::Struct,

	/// Consecutive failures since the last recorded success.
	FailureCount:u32,

	/// Whether the circuit is currently open.
	IsOpen:bool,

	/// When the circuit last opened (for `ResetTimeout`).
	OpenedAt:Option<std::time::Instant>,

	/// Successful probes recorded since the circuit became half-open.
	HalfOpenSuccesses:u32,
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
	//! - The breaker enforces `FailureThreshold`, `ResetTimeout` (half-open
	//!   after the timeout) and `SuccessThreshold` (probes needed to close); it
	//!   has no background timer and evaluates the timeout at call time.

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

		/// The breaker opens at `FailureThreshold`, allows a probe after
		/// `ResetTimeout` (half-open) and closes only after `SuccessThreshold`
		/// successful probes; a failure in half-open reopens it.
		#[test]
		fn HalfOpenClosesAfterSuccessThreshold() {
			let mut Breaker = super::super::Struct::New(Struct {
				FailureThreshold:2,

				ResetTimeout:Duration::from_millis(10),

				SuccessThreshold:2,
			});

			Breaker.RecordFailure();

			assert!(Breaker.IsClosed());

			Breaker.RecordFailure();

			assert!(!Breaker.IsClosed());

			std::thread::sleep(Duration::from_millis(15));

			assert!(Breaker.IsClosed(), "half-open probe allowed");

			Breaker.RecordSuccess();

			assert!(Breaker.IsClosed());

			assert_eq!(Breaker.FailureCount, 2, "one probe is not enough");

			Breaker.RecordSuccess();

			assert!(Breaker.IsClosed());

			assert_eq!(Breaker.FailureCount, 0, "closed after two probes");
		}
	}
}

impl Struct {

	/// Creates a new circuit breaker with the given configuration.
	pub fn New(Configuration:Configuration::Struct) -> Self {
		Self {
			Configuration,

			FailureCount:0,

			HalfOpenSuccesses:0,

			IsOpen:false,

			OpenedAt:None,
		}
	}

	/// Whether the circuit is open and `ResetTimeout` has elapsed (half-open:
	/// probes are allowed).
	fn InHalfOpen(&self) -> bool {
		self.IsOpen
			&& self.OpenedAt.is_some_and(|At| {
				At.elapsed() >= self.Configuration.ResetTimeout
			})
	}

	/// Returns `true` if the circuit allows requests through: closed, or open
	/// with `ResetTimeout` elapsed (half-open probe).
	pub fn IsClosed(&self) -> bool { !self.IsOpen || self.InHalfOpen() }

	/// Records a successful request. In half-open, probes count toward
	/// `SuccessThreshold` and the circuit closes when it is reached; in closed
	/// state the failure counter resets.
	pub fn RecordSuccess(&mut self) {
		if self.IsOpen {
			if self.InHalfOpen() {
				self.HalfOpenSuccesses =
					self.HalfOpenSuccesses.saturating_add(1);

				if self.HalfOpenSuccesses >= self.Configuration.SuccessThreshold
				{
					self.IsOpen = false;

					self.OpenedAt = None;

					self.HalfOpenSuccesses = 0;

					self.FailureCount = 0;
				}
			}

			return;
		}

		self.FailureCount = 0;

		self.HalfOpenSuccesses = 0;
	}

	/// Records a failed request, potentially opening the circuit; a failure in
	/// half-open reopens it and restarts `ResetTimeout`.
	pub fn RecordFailure(&mut self) {
		if self.IsOpen {
			if self.InHalfOpen() {
				self.HalfOpenSuccesses = 0;

				self.OpenedAt = Some(std::time::Instant::now());
			}

			return;
		}

		self.FailureCount += 1;

		if self.FailureCount >= self.Configuration.FailureThreshold {
			self.IsOpen = true;

			self.OpenedAt = Some(std::time::Instant::now());

			self.HalfOpenSuccesses = 0;
		}
	}
}
