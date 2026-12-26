//! # Transport::Response::Validate: Struct method

impl Struct {

	/// Validates the response's correlation id and success/error agreement.
	///
	/// # Errors
	///
	/// Returns a message when `CorrelationIdentifier` is empty, when
	/// `Success` is `true` and `Error` is set, or when `Success` is `false`
	/// and `Error` is absent.
	pub fn Validate(&self) -> Result<(), String> {
		if self.CorrelationIdentifier.is_empty() {
			return Err("correlation_id cannot be empty".to_string());
		}

		if self.Success && self.Error.is_some() {
			return Err("success response must not have error".to_string());
		}

		C!(Guard(
			self.Success || self.Error.is_some(),

			"error response must have error field".to_string()
		));

		Ok(())
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, Struct};
