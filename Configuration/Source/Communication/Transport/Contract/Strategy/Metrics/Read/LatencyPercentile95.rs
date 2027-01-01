//! # Transport::Strategy::Metrics::LatencyPercentile95: Struct method

impl StrategyMetricsRow {

	/// Computes a 95th-percentile estimate from the stored `(count, sum, sum
	/// of squares)`; returns `None` when fewer than 20 samples are recorded.
	pub fn LatencyPercentile95(&self) -> Option<f64> {
		let (Count, Sum, SumSquared) = self.LatencyMillisecondsHistogram?;

		if Count < 20 {
			return None;
		}

		let Mean = Sum / Count as f64;

		let Variance = (SumSquared / Count as f64 - Mean * Mean).max(0.0);

		Some(Mean + 1.645 * Variance.sqrt())
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
