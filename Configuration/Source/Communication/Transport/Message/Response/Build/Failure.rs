//! # Transport::Response::Failure: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Strategy, Timestamp};
use crate::Transport::Timestamp::Generator::Trait as _;

use super::super::{Error, Struct};

impl Struct {
	/// Creates a new error response with the given correlation ID and error.
	pub fn Failure(
	CorrelationIdentifier:Correlation::Type,

	Error:Error::Struct,

	Payload:Option<Vec<u8>>,
	) -> Self {
	Self {
		CorrelationIdentifier,

		Error:Some(Error),

		GeneratedAt:Timestamp::System::Struct::Now(),

		Metadata:HashMap::new(),

		Payload:C!(Payload |> Default),

		Success:false,
	}
	}
}
