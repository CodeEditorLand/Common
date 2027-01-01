//! # Transport::Strategy::Metrics::Test::StateIsTyped: setting a breaker state is reflected by CircuitBreaker

/// Setting a breaker state is reflected by `CircuitBreaker`.
#[test]
fn Fn() {

	let mut Metrics = StrategyMetricsRow::New();

	Metrics.SetCircuitBreakerState(Breaker::StrategyBreaker::Open);

	assert_eq!(Metrics.CircuitBreaker(), Breaker::StrategyBreaker::Open);

	Metrics.SetCircuitBreakerState(Breaker::StrategyBreaker::HalfOpen);

	assert_eq!(Metrics.CircuitBreaker(), Breaker::StrategyBreaker::HalfOpen);

	Metrics.SetCircuitBreakerState(Breaker::StrategyBreaker::Closed);

	assert_eq!(Metrics.CircuitBreaker(), Breaker::StrategyBreaker::Closed);
}

use crate::Transport::Strategy::Breaker;

use super::super::StrategyMetricsRow;
