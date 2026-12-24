//! # Transport::Config::WithRetryBaseDelay: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Sets the base retry delay for exponential backoff.
	pub fn WithRetryBaseDelay(mut self, Delay:Duration) -> Self {
	self.RetryBaseDelay = Delay;

	self
	}
}
