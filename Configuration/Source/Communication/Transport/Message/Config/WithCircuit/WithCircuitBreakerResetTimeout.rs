//! # Transport::Config::WithCircuitBreakerResetTimeout: Struct method

impl Struct {

	/// Sets the circuit breaker reset timeout.
	pub fn WithCircuitBreakerResetTimeout(mut self, Timeout:Duration) -> Self {
		self.CircuitBreakerResetTimeout = Timeout;

		self
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
