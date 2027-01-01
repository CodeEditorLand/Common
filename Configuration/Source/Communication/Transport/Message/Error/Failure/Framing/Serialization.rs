//! # Transport::Error::Serialization: Struct method

/// Convenience constructors for common transport errors.
impl MessageErrorRow {

	/// Serialization error.
	pub fn Serialization(Message:impl Into<String>) -> Self {
		Self::New(Code::StrategyCodeEnum::SerializationError, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::MessageErrorRow;
