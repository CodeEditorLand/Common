//! # Transport::Strategy::Metrics::Test::StateIsTyped: setting a breaker state is reflected by CircuitBreaker

/// Setting a breaker state is reflected by `CircuitBreaker`.
#[test]
fn Fn() {

	let mut Metrics = Struct::New();

	Metrics.SetCircuitBreakerState(Breaker::Enum::Open);

	assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::Open);

	Metrics.SetCircuitBreakerState(Breaker::Enum::HalfOpen);

	assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::HalfOpen);

	Metrics.SetCircuitBreakerState(Breaker::Enum::Closed);

	assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::Closed);
}

use crate::Transport::Strategy::Breaker;

use super::super::Struct;
