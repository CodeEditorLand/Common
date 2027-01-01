//! # Transport::Config::WithHealthCheckInterval: Struct method

impl MessageConfiguration {

	/// Sets the health check interval.
	pub fn WithHealthCheckInterval(mut self, Interval:Duration) -> Self {
		self.HealthCheckInterval = Interval;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
