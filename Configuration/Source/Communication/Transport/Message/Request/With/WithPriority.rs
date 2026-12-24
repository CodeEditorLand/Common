//! # Transport::Request::WithPriority: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;

impl Struct {
	/// Sets the request priority.
	pub fn WithPriority(mut self, Priority:u32) -> Self {
	self.Metadata.insert("priority".to_string(), Priority.to_string());

	self
	}
}
