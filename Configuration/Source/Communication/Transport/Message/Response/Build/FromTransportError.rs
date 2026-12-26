//! # Transport::Response::FromTransportError: Struct method

impl Struct {

	/// Creates a new error response from a transport error.
	pub fn FromTransportError(
		CorrelationIdentifier:Correlation::Type,

		TransportError:&crate::Transport::Error::Struct,
	) -> Self {
		Self::Failure(
			CorrelationIdentifier,

			Error::Struct {
				Code:TransportError.Code,
				Details:HashMap::new(),
				Message:TransportError.Message.clone(),
			},

			None,
		)
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, Struct};
