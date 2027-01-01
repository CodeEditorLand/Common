//! # Transport::Config::WithRetryJitter: Struct method

impl MessageConfiguration {

	/// Enables or disables retry jitter.
	pub fn WithRetryJitter(mut self, Enabled:bool) -> Self {
		self.RetryJitterEnabled = Enabled;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
