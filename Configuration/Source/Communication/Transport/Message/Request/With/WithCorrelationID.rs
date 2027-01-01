//! # Transport::Request::WithCorrelationID: Struct method

impl MessageRequestRow {

	/// Sets the correlation ID explicitly.
	pub fn WithCorrelationID(
		mut self,

		CorrelationID:Correlation::TimeCorrelationType,
	) -> Self {
		self.CorrelationID = Some(CorrelationID);

		self
	}
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::MessageRequestRow;
