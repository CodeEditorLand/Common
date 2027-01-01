//! # Transport::Config::WithMetricsEnabled: Struct method

impl MessageConfiguration {

	/// Enables or disables metrics collection.
	pub fn WithMetricsEnabled(mut self, Enabled:bool) -> Self {
		self.MetricsEnabled = Enabled;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
