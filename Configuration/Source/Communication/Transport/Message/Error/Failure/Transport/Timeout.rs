//! # Transport::Error::Timeout: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {
	/// Timeout error: operation exceeded deadline.
	pub fn Timeout(Message: impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::Timeout, Message)
			.WithTransportKind("unknown")
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;
use super::super::super::MessageErrorRow;
