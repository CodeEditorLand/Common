//! # Transport::Strategy::Metrics::IncrementRequestFailure: Struct method

impl StrategyMetricsRow {

	/// Increments the RequestsTotal and RequestsFailed counters.
	pub fn IncrementRequestFailure(&mut self) {
		self.RequestsTotal += 1;

		self.RequestsFailed += 1;
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
