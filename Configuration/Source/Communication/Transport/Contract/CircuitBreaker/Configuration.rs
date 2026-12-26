//! # Transport::CircuitBreaker::Configuration: breaker thresholds
//!
//! ## Contract
//!
//! - `Struct` holds `FailureThreshold` (default `5`), `ResetTimeout` (default
//!   60 s) and `SuccessThreshold` (default `2`).
//! - `From<&Transport::Config::Struct>` projects `FailureThreshold` and
//!   `ResetTimeout` from the shared configuration and keeps `SuccessThreshold`
//!   at its default (mechanism: `From` impl).
//!
//! ## Limits
//!
//! - The breaker enforces `FailureThreshold`, `ResetTimeout` (half-open after
//!   the timeout) and `SuccessThreshold` (probes needed to close); it has no
//!   background timer and evaluates the timeout at call time.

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

/// Default thresholds: 5 failures, 60 s reset timeout, 2 success probes.
mod ImplDefault;

/// Project the shared transport configuration onto the breaker view.
mod ImplFromConfigStructRef;

/// Breaker threshold and state-machine tests.
#[cfg(test)]
mod Test;

use std::time::Duration;
