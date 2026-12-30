//! # Transport::Error::Remote: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Remote error: the remote endpoint returned an error.
	pub fn Remote(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::RemoteError, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
