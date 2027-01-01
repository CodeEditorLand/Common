//! # Transport::Error::IsRetryable: Struct method

impl MessageErrorRow {

	/// Returns `true` if this error is retryable.
	pub fn IsRetryable(&self) -> bool { self.Code.IsRetryable() }
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
