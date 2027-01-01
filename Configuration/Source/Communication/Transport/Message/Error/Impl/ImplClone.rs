//! # Transport::Error::Clone: Struct implementation

impl Clone for MessageErrorRow {
	fn clone(&self) -> Self {
		Self {
			Code: self.Code,

			Context: self.Context.clone(),

			CorrelationID: self.CorrelationID.clone(),

			Message: self.Message.clone(),

			Method: self.Method.clone(),

			RetryAttempt: self.RetryAttempt,

			Source: None,

			TransportKind: self.TransportKind.clone(),
		}
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;
use super::super::MessageErrorRow;
