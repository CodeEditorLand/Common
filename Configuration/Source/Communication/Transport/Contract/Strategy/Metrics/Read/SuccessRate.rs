//! # Transport::Strategy::Metrics::SuccessRate: Struct method

impl StrategyMetricsRow {

	/// Computes the success rate as a percentage (0-100).
	pub fn SuccessRate(&self) -> Option<f64> {
		let Total = self.RequestsTotal;

		if Total == 0 {
			None
		} else {
			Some((self.RequestsSuccessful as f64 / Total as f64) * 100.0)
		}
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
