//! # Transport::CircuitBreaker: fault tolerance for one transport
//!
//! ## Contract
//!
//! - `Struct::New(Configuration)` / `With_Clock(Configuration, Clock)`,
//!   `IsClosed()`, `RecordSuccess()` and `RecordFailure()` track consecutive
//!   failures for one transport; the open and half-open instants are monotonic
//!   uptime readings from the injected `Hosted::Time::Clock::Clock`.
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
//! - The half-open check reads the injected clock's uptime at call time; there
//!   is no background timer.

/// A circuit breaker wrapping one transport.
#[derive(Clone)]
pub struct ContractCircuitBreaker {
	/// Breaker thresholds.
	Configuration: Configuration::CircuitBreakerConfigurationRow,

	/// Injected monotonic clock for the open timeout.
	Clock: Arc<dyn Hosted::Time::Clock::Clock>,

	/// Consecutive failures since the last recorded success.
	FailureCount: u32,

	/// Whether the circuit is currently open.
	IsOpen: bool,

	/// Uptime when the circuit last opened (for `ResetTimeout`).
	OpenedAt: Option<std::time::Duration>,

	/// Successful probes recorded since the circuit became half-open.
	HalfOpenSuccesses: u32,
}

/// Breaker thresholds.
pub mod Configuration;

/// Creates a new circuit breaker with the given configuration.
mod New;

/// Whether the circuit is open and ResetTimeout has elapsed.
mod InHalfOpen;

/// Returns true if the circuit allows requests through.
mod IsClosed;

/// Records a successful request.
mod RecordSuccess;

/// Records a failed request, potentially opening the circuit.
mod RecordFailure;

use std::sync::Arc;

impl std::fmt::Debug for ContractCircuitBreaker {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("Configuration", &self.Configuration)
			.field("FailureCount", &self.FailureCount)
			.field("IsOpen", &self.IsOpen)
			.field("OpenedAt", &self.OpenedAt)
			.field("HalfOpenSuccesses", &self.HalfOpenSuccesses)
			.finish()
	}
}
