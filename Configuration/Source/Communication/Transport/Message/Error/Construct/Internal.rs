//! # Transport::Error::Internal: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {

	/// Internal error: something went wrong inside the transport.
	pub fn Internal(Message:impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::InternalError, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
