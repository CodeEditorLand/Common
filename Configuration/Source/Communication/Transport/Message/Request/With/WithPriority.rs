//! # Transport::Request::WithPriority: Struct method

impl Struct {

	/// Sets the request priority.
	pub fn WithPriority(mut self, Priority:u32) -> Self {
		self.Metadata.insert("priority".to_string(), Priority.to_string());

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;
