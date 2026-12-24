//! # Transport::Config::WithMetricsEnabled: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Enables or disables metrics collection.
	pub fn WithMetricsEnabled(mut self, Enabled:bool) -> Self {
	self.MetricsEnabled = Enabled;

	self
	}
}
