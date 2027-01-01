//! # Transport::Config::WithMaximumRetries: Struct method

impl MessageConfiguration {

	/// Sets the maximum number of retry attempts.
	pub fn WithMaximumRetries(mut self, MaximumRetries:u32) -> Self {
		self.MaximumRetries = MaximumRetries;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
