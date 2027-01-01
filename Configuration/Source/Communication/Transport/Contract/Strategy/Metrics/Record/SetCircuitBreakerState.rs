//! # Transport::Strategy::Metrics::SetCircuitBreakerState: Struct method

impl StrategyMetricsRow {

	/// Updates the circuit breaker state.
	pub fn SetCircuitBreakerState(&mut self, State:Breaker::StrategyBreaker) {
		self.CircuitBreakerState = State;
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
