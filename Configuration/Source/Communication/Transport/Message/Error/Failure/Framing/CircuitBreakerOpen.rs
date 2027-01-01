//! # Transport::Error::CircuitBreakerOpen: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {
	/// Circuit breaker open error: request rejected due to circuit breaker.
	pub fn CircuitBreakerOpen() -> Self {
		Self::New(
			Code::StrategyCodeEnum::CircuitBreakerOpen,
			"Circuit breaker is open",
		)
		.WithTransportKind("unknown")
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;
use super::super::super::MessageErrorRow;
