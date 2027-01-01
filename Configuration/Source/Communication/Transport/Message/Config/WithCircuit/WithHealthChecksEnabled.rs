//! # Transport::Config::WithHealthChecksEnabled: Struct method

impl MessageConfiguration {

	/// Enables or disables health checks.
	pub fn WithHealthChecksEnabled(mut self, Enabled:bool) -> Self {
		self.HealthChecksEnabled = Enabled;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
