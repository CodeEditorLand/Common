//! # Transport::Error::WithCorrelationIdentifier: Struct method

impl Struct {

	/// Sets the correlation/request ID on this error.
	pub fn WithCorrelationIdentifier(
		mut self,

		CorrelationIdentifier:&str,
	) -> Self {
		self.CorrelationIdentifier = Some(CorrelationIdentifier.to_string());

		self
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
