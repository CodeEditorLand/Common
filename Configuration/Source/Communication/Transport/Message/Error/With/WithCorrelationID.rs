//! # Transport::Error::WithCorrelationID: Struct method

impl MessageErrorRow {

	/// Sets the correlation/request ID on this error.
	pub fn WithCorrelationID(mut self, CorrelationID:&str) -> Self {
		self.CorrelationID = Some(CorrelationID.to_string());

		self
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
