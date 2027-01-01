//! # Transport::Response::Success: Struct method

impl MessageResponseRow {
	/// Creates a new successful response with the given correlation ID and
	/// payload.
	pub fn Success(
		CorrelationID: Correlation::TimeCorrelationType,

		Payload: Vec<u8>,
	) -> Self {
		Self {
			CorrelationID,

			Error: None,

			GeneratedAt: Timestamp::System::TimestampSystem::Now(),

			Metadata: BBTreeMap::new(),

			Payload,

			Success: true,
		}
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::{
	Correlation,
	Strategy,
	Timestamp,
	Timestamp::Generator::TimestampGeneratorTrait as _,
};
use super::super::{Error, MessageResponseRow};
