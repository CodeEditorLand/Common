//! # Transport::Error::InvalidRequest: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Invalid request error: bad parameters or format.
	pub fn InvalidRequest(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::InvalidRequest, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
