//! # Transport::Request::WithCorrelationIdentifier: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;

impl Struct {
	/// Sets the correlation ID explicitly.
	pub fn WithCorrelationIdentifier(
	mut self,

	CorrelationIdentifier:Correlation::Type,
	) -> Self {
	self.CorrelationIdentifier = Some(CorrelationIdentifier);

	self
	}
}
