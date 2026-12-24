//! # Transport::Response::Success: Struct method

impl Struct {
	/// Creates a new successful response with the given correlation ID and
	/// payload.
	pub fn Success(
	CorrelationIdentifier:Correlation::Type,

	Payload:Vec<u8>,
	) -> Self {
	Self {
		CorrelationIdentifier,

		Error:None,

		GeneratedAt:Timestamp::System::Struct::Now(),

		Metadata:HashMap::new(),

		Payload,

		Success:true,
	}
	}
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Strategy, Timestamp};
use crate::Transport::Timestamp::Generator::Trait as _;

use super::super::{Error, Struct};
