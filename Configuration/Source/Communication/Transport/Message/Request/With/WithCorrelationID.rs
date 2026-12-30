//! # Transport::Request::WithCorrelationID: Struct method

impl Struct {

	/// Sets the correlation ID explicitly.
	pub fn WithCorrelationID(
		mut self,

		CorrelationID:Correlation::Type,
	) -> Self {
		self.CorrelationID = Some(CorrelationID);

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;
