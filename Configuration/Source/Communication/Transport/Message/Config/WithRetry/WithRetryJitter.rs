//! # Transport::Config::WithRetryJitter: Struct method

impl Struct {

	/// Enables or disables retry jitter.
	pub fn WithRetryJitter(mut self, Enabled:bool) -> Self {
		self.RetryJitterEnabled = Enabled;

		self
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
