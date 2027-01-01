//! # Transport::Strategy::Metrics::Reset: Struct method

impl StrategyMetricsRow {

	/// Resets all cumulative metrics to zero.
	pub fn Reset(&mut self) { *self = Self::New(); }
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
