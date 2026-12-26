//! # Transport::Request::WithTimeout: Struct method

impl Struct {

	/// Sets the request timeout in milliseconds.
	pub fn WithTimeout(mut self, TimeoutMilliseconds:u64) -> Self {
		self.Metadata
			.insert("timeout_ms".to_string(), TimeoutMilliseconds.to_string());

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;
