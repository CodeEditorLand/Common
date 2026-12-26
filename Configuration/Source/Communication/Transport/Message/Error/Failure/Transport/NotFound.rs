//! # Transport::Error::NotFound: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Not found error: resource or transport not found.
	pub fn NotFound(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::NotFound, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
