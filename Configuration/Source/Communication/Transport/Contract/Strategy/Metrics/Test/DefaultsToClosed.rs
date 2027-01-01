//! # Transport::Strategy::Metrics::Test::DefaultsToClosed: a new metrics container reports Closed

/// A new metrics container must not claim the breaker is open: the state a
/// new transport is in is `Closed`.
#[test]
fn Fn() {
	assert_eq!(
		StrategyMetricsRow::New().CircuitBreaker(),
		Breaker::StrategyBreaker::Closed
	);
}

use crate::Transport::Strategy::Breaker;
use super::super::StrategyMetricsRow;
