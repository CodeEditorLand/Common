//! # Transport::Error::IsRetryable: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl Struct {
	/// Returns `true` if this error is retryable.
	pub fn IsRetryable(&self) -> bool { self.Code.IsRetryable() }
}
