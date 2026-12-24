//! # Transport::Error::WithMethod: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl Struct {
	/// Sets the method name on this error.
	pub fn WithMethod(mut self, Method:&str) -> Self {
	self.Method = Some(Method.to_string());

	self
	}
}
