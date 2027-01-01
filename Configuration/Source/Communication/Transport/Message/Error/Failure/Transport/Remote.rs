//! # Transport::Error::Remote: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {

	/// Remote error: the remote endpoint returned an error.
	pub fn Remote(Message:impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::RemoteError, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::MessageErrorRow;
