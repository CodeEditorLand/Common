//! # Transport::Error::PartialEq: Struct implementation

impl PartialEq for Struct {

	fn eq(&self, Other:&Self) -> bool {
		self.Code == Other.Code
			&& self.Message == Other.Message
			&& self.TransportKind == Other.TransportKind
			&& self.Method == Other.Method
			&& self.CorrelationIdentifier == Other.CorrelationIdentifier
			&& self.RetryAttempt == Other.RetryAttempt
			&& self.Context == Other.Context
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
