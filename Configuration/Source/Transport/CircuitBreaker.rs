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

/// The thresholds this breaker is configured with.
pub mod Configuration;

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
