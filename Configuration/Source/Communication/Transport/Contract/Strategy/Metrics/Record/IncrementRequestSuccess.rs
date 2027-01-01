//! # Transport::Strategy::Metrics::IncrementRequestSuccess: Struct method

impl StrategyMetricsRow {

	/// Increments the RequestsTotal and RequestsSuccessful counters.
	pub fn IncrementRequestSuccess(&mut self) {
		self.RequestsTotal += 1;

		self.RequestsSuccessful += 1;
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
