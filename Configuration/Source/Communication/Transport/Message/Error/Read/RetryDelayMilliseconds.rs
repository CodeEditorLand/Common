//! # Transport::Error::RetryDelayMilliseconds: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl Struct {
	/// Returns the recommended retry delay in milliseconds.
	pub fn RetryDelayMilliseconds(&self) -> u64 {
	self.Code.RecommendedRetryDelayMilliseconds()
	}
}
