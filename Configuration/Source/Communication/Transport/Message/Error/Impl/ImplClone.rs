//! # Transport::Error::Clone: Struct implementation

impl Clone for Struct {

	fn clone(&self) -> Self {
		Self {
			Code:self.Code,

			Context:self.Context.clone(),

			CorrelationIdentifier:self.CorrelationIdentifier.clone(),

			Message:self.Message.clone(),

			Method:self.Method.clone(),

			RetryAttempt:self.RetryAttempt,

			Source:None,

			TransportKind:self.TransportKind.clone(),
		}
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
