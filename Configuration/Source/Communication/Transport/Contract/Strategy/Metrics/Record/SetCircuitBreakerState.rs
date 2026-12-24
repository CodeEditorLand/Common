//! # Transport::Strategy::Metrics::SetCircuitBreakerState: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// Updates the circuit breaker state.
	pub fn SetCircuitBreakerState(&mut self, State:Breaker::Enum) {
	self.CircuitBreakerState = State;
	}
}
