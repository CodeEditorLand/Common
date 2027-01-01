//! # Transport::Strategy::Metrics::Test::ResetClearsTheState: Reset returns the breaker state to the initial one

/// `Reset` returns the breaker state to the initial one, not to a stale
/// value.
#[test]
fn Fn() {

	let mut Metrics = StrategyMetricsRow::New();

	Metrics.SetCircuitBreakerState(Breaker::StrategyBreaker::Open);

	Metrics.Reset();

	assert_eq!(Metrics.CircuitBreaker(), Breaker::StrategyBreaker::Closed);
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
