//! # Transport::Error::Timeout: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Timeout error: operation exceeded deadline.
	pub fn Timeout(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::Timeout, Message).WithTransportKind("unknown")
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
