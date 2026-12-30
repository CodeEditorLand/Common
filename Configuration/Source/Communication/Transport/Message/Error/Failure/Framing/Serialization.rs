//! # Transport::Error::Serialization: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Serialization error.
	pub fn Serialization(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::SerializationError, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
