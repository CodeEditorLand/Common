//! # Transport::Config::WithHealthCheckInterval: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Sets the health check interval.
	pub fn WithHealthCheckInterval(mut self, Interval:Duration) -> Self {
	self.HealthCheckInterval = Interval;

	self
	}
}
