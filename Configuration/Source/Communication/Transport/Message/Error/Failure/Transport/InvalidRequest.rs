//! # Transport::Error::InvalidRequest: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {

	/// Invalid request error: bad parameters or format.
	pub fn InvalidRequest(Message:impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::InvalidRequest, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::MessageErrorRow;
