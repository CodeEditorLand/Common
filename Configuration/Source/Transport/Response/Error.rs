//! # Transport::Response::Error: the failure a response carries
//!
//! ## Contract
//!
//! - `Struct::New(Code, Message) -> Self`: builds a failure with empty
//!   `Details`.
//! - `WithDetail(Key, Value) -> Self`: inserts one key-value pair into
//!   `Details`.
//! - `Display` renders the message, the debug form of `Code`, and every detail
//!   pair as `key=value`, in ascending key order.
//!
//! ## Limits
//!
//! - `Details` serializes in `HashMap` iteration order.
//! - Nothing at this level: it is a plain data type; the transport owns
//!   classifying failures into codes.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::super::Strategy::Code;

/// Error information within a response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Error code indicating the failure type.
	pub Code:Code::Enum,

	/// Human-readable error message.
	pub Message:String,

	/// Optional additional details as key-value pairs.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub Details:HashMap<String, String>,
}

impl Struct {
	/// Creates a new error with the given code and message.
	pub fn New(Code:Code::Enum, Message:impl Into<String>) -> Self {
		Self { Code, Details:HashMap::new(), Message:Message.into() }
	}

	/// Adds a detail key-value pair to the error.
	pub fn WithDetail(
		mut self,

		Key:impl Into<String>,

		Value:impl Into<String>,
	) -> Self {
		self.Details.insert(Key.into(), Value.into());

		self
	}
}

impl std::fmt::Display for Struct {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{} (code: {:?})", self.Message, self.Code)?;

		if !self.Details.is_empty() {
			let mut DetailsString:Vec<String> = self
				.Details
				.iter()
				.map(|(Key, Value)| format!("{}={}", Key, Value))
				.collect();

			DetailsString.sort();

			write!(Formatter, " [{}]", DetailsString.join(", "))?;
		}

		Ok(())
	}
}

impl std::error::Error for Struct {}
