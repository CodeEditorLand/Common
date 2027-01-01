//! # Transport::Error::NotSupported: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {

	/// Not supported error: feature not implemented by this transport.
	pub fn NotSupported(Message:impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::NotSupported, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::MessageErrorRow;
