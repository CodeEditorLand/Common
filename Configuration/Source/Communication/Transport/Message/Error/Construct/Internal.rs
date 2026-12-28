//! # Transport::Error::Internal: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Internal error: something went wrong inside the transport.
	pub fn Internal(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::InternalError, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
