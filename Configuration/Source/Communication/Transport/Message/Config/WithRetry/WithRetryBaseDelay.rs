//! # Transport::Config::WithRetryBaseDelay: Struct method

impl MessageConfiguration {

	/// Sets the base retry delay for exponential backoff.
	pub fn WithRetryBaseDelay(mut self, Delay:Duration) -> Self {
		self.RetryBaseDelay = Delay;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
