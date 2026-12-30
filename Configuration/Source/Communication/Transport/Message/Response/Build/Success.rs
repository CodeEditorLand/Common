//! # Transport::Response::Success: Struct method

impl Struct {
	/// Creates a new successful response with the given correlation ID and
	/// payload.
	pub fn Success(CorrelationID:Correlation::Type, Payload:Vec<u8>) -> Self {
		Self {
			CorrelationID,

			Error:None,

			GeneratedAt:Timestamp::System::Struct::Now(),

			Metadata:BBTreeMap::new(),

			Payload,

			Success:true,
		}
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::{
	Correlation,
	Strategy,
	Timestamp,
	Timestamp::Generator::Trait as _,
};
use super::super::{Error, Struct};
