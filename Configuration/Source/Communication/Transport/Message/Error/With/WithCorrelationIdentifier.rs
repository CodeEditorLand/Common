//! # Transport::Error::WithCorrelationIdentifier: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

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
