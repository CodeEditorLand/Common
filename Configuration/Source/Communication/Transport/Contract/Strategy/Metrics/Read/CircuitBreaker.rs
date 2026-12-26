//! # Transport::Strategy::Metrics::CircuitBreaker: Struct method

impl Struct {

	/// The current circuit-breaker state.
	pub fn CircuitBreaker(&self) -> Breaker::Enum { self.CircuitBreakerState }
}

use crate::Transport::Strategy::Breaker;

use super::super::Struct;
