//! # Transport::Response::Error: the failure a response carries
//!
//! Exports: `Struct`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::super::Strategy::Code::Enum;

/// Error information within a response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Error code indicating the failure type.
	pub Code:Strategy::Code::Enum,

	/// Human-readable error message.
	pub Message:String,

	/// Optional additional details as key-value pairs.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub Details:HashMap<String, String>,
}

impl Struct {
	/// Creates a new error with the given code and message.
	pub fn New(Code:Strategy::Code::Enum, Message:impl Into<String>) -> Self {
		Self { Code, Message:Message.into(), Details:HashMap::new() }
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
			let DetailsString:Vec<String> = self
				.Details
				.iter()
				.map(|(Key, Value)| format!("{}={}", Key, Value))
				.collect();

			write!(Formatter, " [{}]", DetailsString.join(", "))?;
		}

		Ok(())
	}
}

impl std::error::Error for Struct {}
