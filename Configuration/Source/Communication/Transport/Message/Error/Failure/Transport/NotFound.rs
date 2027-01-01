//! # Transport::Error::NotFound: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {

	/// Not found error: resource or transport not found.
	pub fn NotFound(Message:impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::NotFound, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::MessageErrorRow;
