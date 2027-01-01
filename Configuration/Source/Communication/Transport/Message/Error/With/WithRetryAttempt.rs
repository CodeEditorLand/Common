//! # Transport::Error::WithRetryAttempt: Struct method

impl MessageErrorRow {

	/// Sets the retry attempt count.
	pub fn WithRetryAttempt(mut self, RetryAttempt:u32) -> Self {
		self.RetryAttempt = RetryAttempt;

		self
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
