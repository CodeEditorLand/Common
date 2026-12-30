//! # Transport::Response::Failure: Struct method

impl Struct {

	/// Creates a new error response with the given correlation ID and error.
	pub fn Failure(
		CorrelationID:Correlation::Type,

		Error:Error::Struct,

		Payload:Option<Vec<u8>>,
	) -> Self {
		Self {
			CorrelationID,

			Error:Some(Error),

			GeneratedAt:Timestamp::System::Struct::Now(),

			Metadata:HashMap::new(),

			Payload:C!(Payload |> Default),

			Success:false,
		}
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{
	Correlation,
	Strategy,
	Timestamp,
	Timestamp::Generator::Trait as _,
};

use super::super::{Error, Struct};
