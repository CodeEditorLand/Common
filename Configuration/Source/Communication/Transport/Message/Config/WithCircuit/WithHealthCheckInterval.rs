//! # Transport::Config::WithHealthCheckInterval: Struct method

impl Struct {

	/// Sets the health check interval.
	pub fn WithHealthCheckInterval(mut self, Interval:Duration) -> Self {
		self.HealthCheckInterval = Interval;

		self
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
