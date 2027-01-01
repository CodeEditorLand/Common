//! # Transport::Response::Failure: Struct method

impl MessageResponseRow {
	/// Creates a new error response with the given correlation ID and error.
	pub fn Failure(
		CorrelationID: Correlation::TimeCorrelationType,

		Error: Error::ResponseErrorRow,

		Payload: Option<Vec<u8>>,
	) -> Self {
		Self {
			CorrelationID,

			Error: Some(Error),

			GeneratedAt: Timestamp::System::TimestampSystem::Now(),

			Metadata: BBTreeMap::new(),

			Payload: C!(Payload |> Default),

			Success: false,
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
