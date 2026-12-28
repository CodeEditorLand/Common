//! # Transport::Strategy::Metrics::Test::DefaultsToClosed: a new metrics container reports Closed

/// A new metrics container must not claim the breaker is open: the state a
/// new transport is in is `Closed`.
#[test]
fn Fn() {

	assert_eq!(Struct::New().CircuitBreaker(), Breaker::Enum::Closed);
}

use crate::Transport::Strategy::Breaker;

use super::super::Struct;
