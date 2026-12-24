//! # Transport::Config::WithCircuitBreakerThreshold: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Sets the circuit breaker failure threshold.
	pub fn WithCircuitBreakerThreshold(mut self, Threshold:u32) -> Self {
	self.CircuitBreakerFailureThreshold = Threshold;

	self
	}
}
