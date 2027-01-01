//! # Transport::Error::WithContext: Struct method

impl MessageErrorRow {
	/// Adds a context key-value pair to this error.
	pub fn WithContext(mut self, Key: &str, Value: &str) -> Self {
		self.Context.insert(Key.to_string(), Value.to_string());

		self
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;
use super::super::MessageErrorRow;
