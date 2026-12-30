//! # Transport::Error::NotSupported: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Not supported error: feature not implemented by this transport.
	pub fn NotSupported(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::NotSupported, Message)
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
