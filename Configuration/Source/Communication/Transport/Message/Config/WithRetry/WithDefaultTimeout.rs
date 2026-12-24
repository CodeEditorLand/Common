//! # Transport::Config::WithDefaultTimeout: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Sets the default request timeout.
	pub fn WithDefaultTimeout(mut self, Timeout:Duration) -> Self {
	self.DefaultTimeout = Timeout;

	self
	}
}
