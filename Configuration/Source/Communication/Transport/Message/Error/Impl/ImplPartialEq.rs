//! # Transport::Error::PartialEq: Struct implementation

impl PartialEq for MessageErrorRow {

	fn eq(&self, Other:&Self) -> bool {
		self.Code == Other.Code
			&& self.Message == Other.Message
			&& self.TransportKind == Other.TransportKind
			&& self.Method == Other.Method
			&& self.CorrelationID == Other.CorrelationID
			&& self.RetryAttempt == Other.RetryAttempt
			&& self.Context == Other.Context
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
