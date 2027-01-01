//! # Transport::Config::WithDefaultTimeout: Struct method

impl MessageConfiguration {

	/// Sets the default request timeout.
	pub fn WithDefaultTimeout(mut self, Timeout:Duration) -> Self {
		self.DefaultTimeout = Timeout;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
