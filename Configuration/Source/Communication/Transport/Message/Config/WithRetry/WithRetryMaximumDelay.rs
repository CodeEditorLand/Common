//! # Transport::Config::WithRetryMaximumDelay: Struct method

impl MessageConfiguration {

	/// Sets the maximum retry delay cap.
	pub fn WithRetryMaximumDelay(mut self, Delay:Duration) -> Self {
		self.RetryMaximumDelay = Delay;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
