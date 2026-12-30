//! # Transport::Strategy::Metrics::Test::ResetClearsTheState: Reset returns the breaker state to the initial one

/// `Reset` returns the breaker state to the initial one, not to a stale
/// value.
#[test]
fn Fn() {

	let mut Metrics = Struct::New();

	Metrics.SetCircuitBreakerState(Breaker::Enum::Open);

	Metrics.Reset();

	assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::Closed);
}

use crate::Transport::Strategy::Breaker;

use super::super::Struct;
