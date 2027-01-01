//! # Transport::Strategy::Metrics::AverageLatency: Struct method

impl StrategyMetricsRow {

	/// Computes the average request latency in milliseconds.
	pub fn AverageLatency(&self) -> Option<f64> {
		let (Count, Sum, _) = self.LatencyMillisecondsHistogram?;

		if Count == 0 { None } else { Some(Sum / Count as f64) }
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
