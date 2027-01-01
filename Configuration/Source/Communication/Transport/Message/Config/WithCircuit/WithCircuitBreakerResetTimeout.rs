//! # Transport::Config::WithCircuitBreakerResetTimeout: Struct method

impl MessageConfiguration {

	/// Sets the circuit breaker reset timeout.
	pub fn WithCircuitBreakerResetTimeout(mut self, Timeout:Duration) -> Self {
		self.CircuitBreakerResetTimeout = Timeout;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
