//! # Transport::Request::Validate: Struct method

impl Struct {

	/// Validates the request's method, correlation id and numeric metadata.
	///
	/// # Errors
	///
	/// Returns a message when `Method` is empty, `CorrelationIdentifier` is
	/// present but empty, `timeout_ms` is not a positive number, or
	/// `priority` is not a number.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Method.is_empty() {
			return Err("method cannot be empty".to_string());
		}

		match &self.CorrelationIdentifier {
			Some(Identifier) => {
				if Identifier.is_empty() {
					return Err("correlation_id cannot be empty if specified"
						.to_string());
				}
			},

			None => {},
		}

		// A present but unparseable deadline is a malformed request, not "no
		// deadline": silently dropping it would run the request unbounded.
		match self.Metadata.get("timeout_ms") {
			Some(Raw) => {
				match Raw.parse::<u64>() {
					Ok(0) => {
						return Err(
							"timeout_ms must be greater than zero".to_string()
						);
					},

					Ok(_) => {},

					Err(_) => {
						return Err(format!(
							"timeout_ms is not a number: {Raw}"
						));
					},
				}
			},

			None => {},
		}

		match self.Metadata.get("priority") {
			Some(Raw) => {
				if Raw.parse::<u32>().is_err() {
					return Err(format!("priority is not a number: {Raw}"));
				}
			},

			None => {},
		}

		for (Key, Value) in &self.Metadata {
			if Key.is_empty() {
				return Err("metadata key cannot be empty".to_string());
			}

			if !Key.bytes().all(|Byte| {
				Byte.is_ascii_alphanumeric()

					|| matches!(Byte, b'_' | b'-' | b'.')
			}) {
				return Err(format!("metadata key is not a token: {Key}"));
			}

			if Value.chars().any(char::is_control) {
				return Err(format!(
					"metadata value for {Key} contains a control character"
				));
			}
		}

		Ok(())
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;
