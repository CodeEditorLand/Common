//! # Transport::Strategy::Metrics::New: Struct method

impl StrategyMetricsRow {

	/// Creates a new, empty metrics container.
	pub fn New() -> Self { Self::default() }
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
