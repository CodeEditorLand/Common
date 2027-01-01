//! # Transport::Error::WithMethod: Struct method

impl MessageErrorRow {

	/// Sets the method name on this error.
	pub fn WithMethod(mut self, Method:&str) -> Self {
		self.Method = Some(Method.to_string());

		self
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
