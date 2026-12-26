//! # Transport::Error::Connection: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Connection error: failed to connect or lost connection.
	pub fn Connection(Message:impl Into<String>) -> Self {
		Self::New(Code::Enum::ConnectionFailed, Message)
			.WithTransportKind("unknown")
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
