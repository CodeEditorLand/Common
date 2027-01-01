//! # Transport::Strategy::Metrics::CircuitBreaker: Struct method

impl StrategyMetricsRow {
	/// The current circuit-breaker state.
	pub fn CircuitBreaker(&self) -> Breaker::StrategyBreaker {
		self.CircuitBreakerState
	}
}

use crate::Transport::Strategy::Breaker;
use super::super::StrategyMetricsRow;
