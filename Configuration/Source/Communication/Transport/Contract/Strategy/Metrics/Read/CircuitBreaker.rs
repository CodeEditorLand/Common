//! # Transport::Strategy::Metrics::CircuitBreaker: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// The current circuit-breaker state.
	pub fn CircuitBreaker(&self) -> Breaker::Enum { self.CircuitBreakerState }
}
