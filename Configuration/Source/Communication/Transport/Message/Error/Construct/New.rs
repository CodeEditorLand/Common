//! # Transport::Error::New: Struct method

impl Struct {

	/// Creates a new transport error with the given code and message.
	pub fn New(Code:Code::Enum, Message:impl Into<String>) -> Self {
		Self {
			Code,

			Context:std::collections::HashMap::new(),

			CorrelationIdentifier:None,

			Message:Message.into(),

			Method:None,

			RetryAttempt:0,

			Source:None,

			TransportKind:String::new(),
		}
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
