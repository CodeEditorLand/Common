//! # Transport::Error::WithContext: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl Struct {
	/// Adds a context key-value pair to this error.
	pub fn WithContext(mut self, Key:&str, Value:&str) -> Self {
	self.Context.insert(Key.to_string(), Value.to_string());

	self
	}
}
