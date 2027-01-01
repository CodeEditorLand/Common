//! # Transport::Request::New: Struct method

impl MessageRequestRow {
	/// Creates a new request with the given method.
	pub fn New(Method: impl Into<String>) -> Self {
		Self {
			CorrelationID: Some(
				Correlation::UUID::CorrelationUUIDRow::Generate(),
			),

			CreatedAt: Timestamp::System::TimestampSystem::Now(),

			Metadata: BBTreeMap::new(),

			Method: Method.into(),

			Payload: Vec::new(),

			TransportHint: None,
		}
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::{
	Correlation,
	Correlation::Generator::CorrelationGenerator as _,
	Timestamp,
	Timestamp::Generator::TimestampGeneratorTrait as _,
	Type,
};
use super::super::MessageRequestRow;
