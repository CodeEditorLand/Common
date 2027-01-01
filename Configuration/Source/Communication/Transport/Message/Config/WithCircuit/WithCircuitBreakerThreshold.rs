//! # Transport::Config::WithCircuitBreakerThreshold: Struct method

impl MessageConfiguration {

	/// Sets the circuit breaker failure threshold.
	pub fn WithCircuitBreakerThreshold(mut self, Threshold:u32) -> Self {
		self.CircuitBreakerFailureThreshold = Threshold;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
